//! Carry the metadata of an MP3 source (ID3 tags, cover art) over to the mastered file.
//!
//! MP3 and WAV outputs get the original ID3v2 frames byte for byte, so nothing is lost by decoding
//! and re-encoding them. FLAC has no ID3; there the frames become Vorbis comments and pictures.
//!
//! Frames that describe the *old audio data* (ReplayGain, iTunes volume and gapless info, seek
//! tables) are left out: they are wrong after mastering, and players would act on them.
use crate::error::{Error, Result};
use crate::preset::Preset;
use flac_codec::metadata as flac;
use id3::frame::Content;
use id3::{Tag, TagLike, Version};
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

const HEADER_LEN: usize = 10;
const V1_LEN: usize = 128;
/// A FLAC metadata block length is a 24-bit number.
const FLAC_BLOCK_MAX: usize = (1 << 24) - 1;

/// What was carried over to one output file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct MetadataReport {
    /// Tag frames written, without pictures.
    pub tags: usize,
    pub pictures: usize,
    /// Source frames the output format cannot hold (FLAC only), e.g. `SYLT`.
    pub skipped: Vec<String>,
}

/// The ID3 tags of an MP3 file.
#[derive(Clone, Debug)]
pub struct SourceTags {
    /// Complete ID3v2 tag including its header.
    v2: Vec<u8>,
    /// Trailing ID3v1 tag.
    v1: Option<Vec<u8>>,
}

impl SourceTags {
    /// Read the tags of an MP3 file. `None` for other file types and for untagged files.
    pub fn read(path: &Path) -> Result<Option<Self>> {
        let is_mp3 = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("mp3"));
        if !is_mp3 {
            return Ok(None);
        }
        let mut f = std::fs::File::open(path)?;
        let v2 = read_v2(&mut f)?.map(|raw| without_stale_frames(&raw).unwrap_or(raw));
        let v1 = read_v1(&mut f)?;
        let v2 = match (v2, &v1) {
            (Some(v2), _) => v2,
            (None, Some(raw)) => v2_from_v1(raw)?,
            (None, None) => return Ok(None),
        };
        Ok(Some(Self { v2, v1 }))
    }

    /// The tags to copy from `path` to its master: none if the preset turns metadata off.
    pub fn read_for(path: &Path, preset: &Preset) -> Result<Option<Self>> {
        if preset.keep_metadata {
            Self::read(path)
        } else {
            Ok(None)
        }
    }

    /// Decode the frames. A damaged frame ends the list early (`false`) instead of failing.
    fn decode(&self) -> (Tag, bool) {
        match Tag::read_from2(std::io::Cursor::new(&self.v2)) {
            Ok(tag) => (tag, true),
            Err(e) => (e.partial_tag.unwrap_or_default(), false),
        }
    }

    fn report(&self) -> MetadataReport {
        let (tag, _) = self.decode();
        let pictures = tag.pictures().count();
        MetadataReport {
            tags: tag.frames().count() - pictures,
            pictures,
            skipped: Vec::new(),
        }
    }

    /// Wrap an encoded MP3 stream in the original tags.
    #[cfg_attr(not(feature = "mp3"), allow(dead_code))]
    pub(crate) fn wrap_mp3(&self, stream: &mut Vec<u8>) -> MetadataReport {
        stream.splice(0..0, self.v2.iter().copied());
        stream.extend(self.v1.iter().flatten());
        self.report()
    }

    /// Append the tag to a finished WAV file as an `id3 ` chunk.
    pub(crate) fn append_to_wav(&self, path: &Path) -> Result<MetadataReport> {
        let too_big = || Error::Encode("WAV would exceed 4 GiB with its metadata".into());
        let mut f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        let len = f.seek(SeekFrom::End(0))?;
        let mut chunk = Vec::with_capacity(self.v2.len() + 10);
        // Chunks start at even offsets; the encoder does not pad an odd data chunk.
        if len % 2 == 1 {
            chunk.push(0);
        }
        chunk.extend(b"id3 ");
        let size = u32::try_from(self.v2.len()).map_err(|_| too_big())?;
        chunk.extend(size.to_le_bytes());
        chunk.extend(&self.v2);
        if self.v2.len() % 2 == 1 {
            chunk.push(0);
        }
        let riff = u32::try_from(len + chunk.len() as u64 - 8).map_err(|_| too_big())?;
        f.write_all(&chunk)?;
        f.seek(SeekFrom::Start(4))?;
        f.write_all(&riff.to_le_bytes())?;
        Ok(self.report())
    }

    /// Convert to FLAC metadata blocks.
    pub(crate) fn to_flac(&self) -> (flac::VorbisComment, Vec<flac::Picture>, MetadataReport) {
        let (tag, complete) = self.decode();
        let mut out = flac::VorbisComment::default();
        let mut pictures = Vec::new();
        let mut rep = MetadataReport::default();
        for frame in tag.frames() {
            let id = frame.id();
            let before = out.fields.len();
            match frame.content() {
                Content::Text(_) if id == "TCON" => {
                    for g in tag.genres_parsed() {
                        add(&mut out, "GENRE", &g);
                    }
                }
                Content::Text(v) => add_text(&mut out, &tag, id, v),
                Content::ExtendedText(t) => add(&mut out, &t.description, &t.value),
                Content::Comment(c) => add(&mut out, "COMMENT", &c.text),
                Content::Lyrics(l) => add(&mut out, "LYRICS", &l.text),
                Content::Link(url) => add(&mut out, id, url),
                Content::ExtendedLink(l) => add(&mut out, "URL", &l.link),
                Content::InvolvedPeopleList(l) => {
                    for p in &l.items {
                        add(&mut out, &p.involvement, &p.involvee);
                    }
                }
                Content::UniqueFileIdentifier(u)
                    if u.owner_identifier == "http://musicbrainz.org" =>
                {
                    let id = String::from_utf8_lossy(&u.identifier);
                    add(&mut out, "MUSICBRAINZ_TRACKID", &id);
                }
                Content::Picture(p) => {
                    let pic = flac_picture(p, &pictures);
                    // 32 bytes of fixed fields besides the strings and the image.
                    let size = 32 + pic.media_type.len() + pic.description.len() + pic.data.len();
                    if size <= FLAC_BLOCK_MAX {
                        pictures.push(pic);
                        rep.pictures += 1;
                    } else {
                        rep.skipped.push(id.into());
                    }
                    continue;
                }
                _ => {
                    rep.skipped.push(id.into());
                    continue;
                }
            }
            rep.tags += usize::from(out.fields.len() > before);
        }
        if !complete {
            rep.skipped.push("unreadable frames".into());
        }
        (out, pictures, rep)
    }
}

/// Add one field per NUL-separated value (ID3v2.4 multi-value text).
fn add(out: &mut flac::VorbisComment, name: &str, value: &str) {
    // Field names are printable ASCII without '='.
    let name: String = name
        .chars()
        .filter(|c| matches!(c, ' '..='}') && *c != '=')
        .collect::<String>()
        .to_ascii_uppercase();
    let name = if name.is_empty() { "COMMENT" } else { &name };
    for v in value.split('\0').filter(|v| !v.is_empty()) {
        out.insert(name, v);
    }
}

fn add_text(out: &mut flac::VorbisComment, tag: &Tag, id: &str, value: &str) {
    let name = match id {
        "TIT1" => "GROUPING",
        "TIT2" => "TITLE",
        "TIT3" => "SUBTITLE",
        "TALB" => "ALBUM",
        "TPE1" => "ARTIST",
        "TPE2" => "ALBUMARTIST",
        "TPE3" => "CONDUCTOR",
        "TPE4" => "REMIXER",
        "TCOM" => "COMPOSER",
        "TEXT" => "LYRICIST",
        "TPUB" => "LABEL",
        "TCOP" => "COPYRIGHT",
        "TSRC" => "ISRC",
        "TBPM" => "BPM",
        "TKEY" => "INITIALKEY",
        "TLAN" => "LANGUAGE",
        "TMOO" => "MOOD",
        "TMED" => "MEDIA",
        "TENC" => "ENCODEDBY",
        "TCMP" => "COMPILATION",
        "TSOT" => "TITLESORT",
        "TSOA" => "ALBUMSORT",
        "TSOP" => "ARTISTSORT",
        "TSO2" => "ALBUMARTISTSORT",
        "TSOC" => "COMPOSERSORT",
        "TDRC" => "DATE",
        "TDRL" => "RELEASEDATE",
        "TDOR" | "TORY" => "ORIGINALDATE",
        "TRCK" | "TPOS" => {
            let (number, total) = if id == "TRCK" {
                ("TRACKNUMBER", "TRACKTOTAL")
            } else {
                ("DISCNUMBER", "DISCTOTAL")
            };
            let (n, t) = value.split_once('/').unwrap_or((value, ""));
            add(out, number, n);
            return add(out, total, t);
        }
        // ID3v2.3 splits the date into TYER (yyyy) and TDAT (ddmm).
        "TYER" => {
            let day = tag.get("TDAT").and_then(|f| f.content().text());
            return match day {
                Some(d) if d.len() == 4 && d.bytes().all(|b| b.is_ascii_digit()) => {
                    add(out, "DATE", &format!("{value}-{}-{}", &d[2..], &d[..2]))
                }
                _ => add(out, "DATE", value),
            };
        }
        "TDAT" if tag.get("TYER").is_some() => return,
        // Keep anything else under its frame id rather than losing it.
        other => other,
    };
    add(out, name, value);
}

fn flac_picture(p: &id3::frame::Picture, existing: &[flac::Picture]) -> flac::Picture {
    use flac::PictureType as T;
    let kind = match u8::from(p.picture_type) {
        1 => T::Png32x32,
        2 => T::GeneralFileIcon,
        3 => T::FrontCover,
        4 => T::BackCover,
        5 => T::LinerNotes,
        6 => T::MediaLabel,
        7 => T::LeadArtist,
        8 => T::Artist,
        9 => T::Conductor,
        10 => T::Band,
        11 => T::Composer,
        12 => T::Lyricist,
        13 => T::RecordingLocation,
        14 => T::DuringRecording,
        15 => T::DuringPerformance,
        16 => T::ScreenCapture,
        17 => T::Fish,
        18 => T::Illustration,
        19 => T::BandLogo,
        20 => T::PublisherLogo,
        _ => T::Other,
    };
    // FLAC allows a single picture of each icon type.
    let icon = matches!(kind, T::Png32x32 | T::GeneralFileIcon);
    let kind = if icon && existing.iter().any(|e| e.picture_type == kind) {
        T::Other
    } else {
        kind
    };
    flac::Picture::new(kind, p.description.as_str(), p.data.as_slice()).unwrap_or_else(|_| {
        // Unknown image type: zero means "not specified" for the dimensions.
        flac::Picture {
            picture_type: kind,
            media_type: p.mime_type.clone(),
            description: p.description.clone(),
            width: 0,
            height: 0,
            color_depth: 0,
            colors_used: None,
            data: p.data.clone(),
        }
    })
}

/// Four bytes with seven bits each; `None` if a high bit is set.
fn syncsafe(b: &[u8]) -> Option<usize> {
    b.iter()
        .try_fold(0, |n, &x| (x < 0x80).then_some(n << 7 | x as usize))
}

fn big_endian(b: &[u8]) -> usize {
    b.iter().fold(0, |n, &x| n << 8 | x as usize)
}

fn read_v2(f: &mut std::fs::File) -> Result<Option<Vec<u8>>> {
    let mut raw = Vec::new();
    f.seek(SeekFrom::Start(0))?;
    Read::by_ref(f)
        .take(HEADER_LEN as u64)
        .read_to_end(&mut raw)?;
    if raw.len() < HEADER_LEN || !raw.starts_with(b"ID3") || !(2..=4).contains(&raw[3]) {
        return Ok(None);
    }
    let Some(size) = syncsafe(&raw[6..10]) else {
        return Ok(None);
    };
    let footer = if raw[3] == 4 && raw[5] & 0x10 != 0 {
        HEADER_LEN
    } else {
        0
    };
    let body = size + footer;
    Read::by_ref(f).take(body as u64).read_to_end(&mut raw)?;
    // A tag that claims more than the file holds is damaged; do not copy audio as a tag.
    Ok((raw.len() == HEADER_LEN + body).then_some(raw))
}

fn read_v1(f: &mut std::fs::File) -> Result<Option<Vec<u8>>> {
    let len = f.seek(SeekFrom::End(0))?;
    if len < V1_LEN as u64 {
        return Ok(None);
    }
    f.seek(SeekFrom::End(-(V1_LEN as i64)))?;
    let mut raw = Vec::new();
    f.read_to_end(&mut raw)?;
    Ok(raw.starts_with(b"TAG").then_some(raw))
}

fn v2_from_v1(raw: &[u8]) -> Result<Vec<u8>> {
    let err = |e: id3::Error| Error::Other(format!("ID3v1 tag: {e}"));
    let v1 = id3::v1::Tag::read_from(std::io::Cursor::new(raw)).map_err(err)?;
    let mut out = Vec::new();
    Tag::from(v1)
        .write_to(&mut out, Version::Id3v24)
        .map_err(err)?;
    Ok(out)
}

/// Copy an ID3v2 tag without the frames that only fit the old audio data. `None` if the frame
/// list cannot be walked safely; the caller then keeps the tag as it is.
fn without_stale_frames(raw: &[u8]) -> Option<Vec<u8>> {
    let (version, flags) = (raw[3], raw[5]);
    let size = syncsafe(&raw[6..10])?;
    let mut body = raw.get(HEADER_LEN..HEADER_LEN + size)?.to_vec();
    if version == 2 && flags & 0x40 != 0 {
        return None; // Compressed with a scheme that was never defined.
    }
    // Up to v2.3 unsynchronisation covers the whole tag; undo it so sizes match the data. In v2.4
    // it is a property of each frame and is copied along with it.
    if version < 4 && flags & 0x80 != 0 {
        let mut prev = 0;
        body.retain(|&b| {
            let stuffed = prev == 0xFF && b == 0;
            prev = b;
            !stuffed
        });
    }
    // Skip the optional extended header (CRC, padding size).
    let mut pos = match (version, flags & 0x40 != 0) {
        (3, true) => 4 + big_endian(body.get(..4)?),
        (4, true) => syncsafe(body.get(..4)?)?,
        _ => 0,
    };
    let (id_len, head_len) = if version == 2 { (3, 6) } else { (4, 10) };
    let mut frames: Vec<u8> = Vec::with_capacity(body.len());
    while body.get(pos).is_some_and(|&b| b != 0) {
        let head = body.get(pos..pos + head_len)?;
        let id = &head[..id_len];
        if !id
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return None;
        }
        let len = match version {
            2 => big_endian(&head[3..6]),
            3 => big_endian(&head[4..8]),
            _ => syncsafe(&head[4..8])?,
        };
        let end = pos + head_len + len;
        let mut data = body.get(pos + head_len..end)?;
        // v2.4 data length indicator.
        if version == 4 && head[9] & 0x01 != 0 {
            data = data.get(4..)?;
        }
        if !is_stale(id, data) {
            frames.extend(&body[pos..end]);
        }
        pos = end;
    }
    let mut out = vec![b'I', b'D', b'3', version, raw[4]];
    // Only the v2.4 unsynchronisation flag still applies.
    out.push(if version == 4 { flags & 0x80 } else { 0 });
    out.extend([21, 14, 7, 0].map(|shift| (frames.len() >> shift & 0x7F) as u8));
    out.extend(frames);
    Some(out)
}

fn is_stale(id: &[u8], data: &[u8]) -> bool {
    // Start of the description, readable in any of the ID3 text encodings.
    let description = |skip: usize| -> String {
        data.iter()
            .skip(skip)
            .filter(|b| !matches!(b, 0 | 0xFE | 0xFF))
            .take(16)
            .map(|b| b.to_ascii_lowercase() as char)
            .collect()
    };
    match id {
        // Volume adjustment, byte-position tables and the old file size.
        b"RVA2" | b"RVAD" | b"RVA" | b"XRVA" | b"RGAD" | b"MLLT" | b"MLL" | b"ASPI" | b"SEEK"
        | b"TSIZ" | b"TSI" => true,
        b"TXXX" | b"TXX" => {
            let d = description(1);
            d.starts_with("replaygain_") || d.starts_with("mp3gain_")
        }
        // Encoding byte plus a three-letter language.
        b"COMM" | b"COM" => {
            let d = description(4);
            d.starts_with("itunnorm") || d.starts_with("itunsmpb")
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{self, Audio, BitDepth};
    use crate::encode::{write_with_tags, EncodeOptions, OutputFormat};
    use id3::frame::{Comment, ExtendedText, Lyrics, Picture, PictureType, Private};
    use id3::Frame;
    use std::path::PathBuf;

    // Smallest PNG header the FLAC writer accepts: 2x3 px, 8-bit RGB.
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x02\0\0\0\x03\x08\x02\0\0\0\0\0\0\0";

    fn source_tag() -> Tag {
        let mut t = Tag::new();
        t.set_title("비 오는 밤");
        t.set_artist("EmotionQ");
        t.set_text("TCON", "(17)");
        t.set_text("TRCK", "3/12");
        t.set_text("TYER", "2026");
        t.set_text("TDAT", "3112");
        let text = |description: &str, value: &str| ExtendedText {
            description: description.into(),
            value: value.into(),
        };
        t.add_frame(text("Suno Model", "v5"));
        t.add_frame(text("replaygain_track_gain", "-9.1 dB"));
        let comment = |description: &str, text: &str| Comment {
            lang: "eng".into(),
            description: description.into(),
            text: text.into(),
        };
        t.add_frame(comment("", "hello"));
        t.add_frame(comment("iTunNORM", " 00001234"));
        t.add_frame(Lyrics {
            lang: "kor".into(),
            description: String::new(),
            text: "첫 줄\n둘째 줄".into(),
        });
        t.add_frame(Private {
            owner_identifier: "x".into(),
            private_data: vec![0xFF, 0xE0, 0, 1],
        });
        for (picture_type, data) in [
            (PictureType::CoverFront, PNG),
            (PictureType::CoverBack, b"not an image".as_slice()),
        ] {
            t.add_frame(Picture {
                mime_type: "image/png".into(),
                picture_type,
                description: "cover".into(),
                data: data.to_vec(),
            });
        }
        t
    }

    fn mp3_with(dir: &Path, tag_bytes: &[u8], v1: &[u8]) -> PathBuf {
        let p = dir.join("in.MP3");
        std::fs::write(&p, [tag_bytes, &[0xFF, 0xFB, 0x90, 0], v1].concat()).unwrap();
        p
    }

    fn encoded(tag: &Tag, version: Version, unsync: bool) -> Vec<u8> {
        let mut out = Vec::new();
        id3::Encoder::new()
            .version(version)
            .unsynchronisation(unsync)
            .padding(64)
            .encode(tag, &mut out)
            .unwrap();
        out
    }

    fn write(tags: &SourceTags, path: &Path, format: OutputFormat) -> MetadataReport {
        // Mono 24-bit with an odd frame count: the WAV data chunk has an odd length.
        let a = Audio::new(48_000, vec![vec![0.25; 4_801]]);
        let o = EncodeOptions {
            format,
            depth: BitDepth::B24,
            dither: false,
            mp3_kbps: 192,
        };
        let rep = write_with_tags(path, &a, &o, Some(tags)).unwrap().unwrap();
        if format != OutputFormat::Mp3 {
            let back = audio::read(path).unwrap();
            assert_eq!(back.frames(), 4_801);
            assert!(back.channels[0].iter().all(|s| (s - 0.25).abs() < 1e-5));
        }
        rep
    }

    #[test]
    fn only_stale_frames_are_dropped_and_the_rest_is_unchanged() {
        let src = source_tag();
        for version in [Version::Id3v23, Version::Id3v24] {
            for unsync in [false, true] {
                let d = tempfile::tempdir().unwrap();
                let raw = encoded(&src, version, unsync);
                let tags = SourceTags::read(&mp3_with(d.path(), &raw, b""))
                    .unwrap()
                    .unwrap();
                let (got, complete) = tags.decode();
                assert!(complete);
                assert_eq!(got.version(), version);
                let want: Vec<&Frame> = src
                    .frames()
                    .filter(|f| {
                        let c = f.content();
                        c.extended_text()
                            .is_none_or(|t| !t.description.starts_with("replaygain"))
                            && c.comment().is_none_or(|t| t.description != "iTunNORM")
                    })
                    .collect();
                assert_eq!(want.len(), src.frames().count() - 2);
                let contents = |v: Vec<&Frame>| -> Vec<(String, Content)> {
                    v.iter()
                        .map(|f| (f.id().to_string(), f.content().clone()))
                        .collect()
                };
                assert_eq!(contents(got.frames().collect()), contents(want));
            }
        }
    }

    #[test]
    fn wav_holds_the_original_tag() {
        let d = tempfile::tempdir().unwrap();
        let raw = encoded(&source_tag(), Version::Id3v23, false);
        let tags = SourceTags::read(&mp3_with(d.path(), &raw, b""))
            .unwrap()
            .unwrap();
        let out = d.path().join("o.wav");
        let rep = write(&tags, &out, OutputFormat::Wav);
        assert_eq!((rep.tags, rep.pictures), (10, 2));
        let bytes = std::fs::read(&out).unwrap();
        let riff = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        assert_eq!(riff as usize, bytes.len() - 8);
        let got = Tag::read_from_path(&out).unwrap();
        assert_eq!(got.title(), Some("비 오는 밤"));
        assert_eq!(got.pictures().next().unwrap().data, PNG);
    }

    #[test]
    fn flac_gets_vorbis_comments_and_pictures() {
        let d = tempfile::tempdir().unwrap();
        let raw = encoded(&source_tag(), Version::Id3v23, false);
        let tags = SourceTags::read(&mp3_with(d.path(), &raw, b""))
            .unwrap()
            .unwrap();
        let out = d.path().join("o.flac");
        let rep = write(&tags, &out, OutputFormat::Flac);
        assert_eq!(rep.pictures, 2);
        assert_eq!(rep.skipped, ["PRIV"]);
        let c: flac::VorbisComment = flac::block(&out).unwrap().unwrap();
        for (name, want) in [
            ("TITLE", "비 오는 밤"),
            ("ARTIST", "EmotionQ"),
            ("GENRE", "Rock"),
            ("TRACKNUMBER", "3"),
            ("TRACKTOTAL", "12"),
            ("DATE", "2026-12-31"),
            ("SUNO MODEL", "v5"),
            ("COMMENT", "hello"),
            ("LYRICS", "첫 줄\n둘째 줄"),
        ] {
            assert_eq!(c.all(name).collect::<Vec<_>>(), [want], "{name}");
        }
        assert_eq!(c.fields.len(), 9, "{:?}", c.fields);
        let pics: Vec<flac::Picture> = flac::blocks_of(&out).map(|p| p.unwrap()).collect();
        assert_eq!(pics[0].picture_type, flac::PictureType::FrontCover);
        assert_eq!((pics[0].width, pics[0].height), (2, 3));
        assert_eq!(pics[0].data, PNG);
        assert_eq!(pics[1].data, b"not an image");
    }

    #[test]
    fn an_unreadable_frame_list_is_copied_as_is() {
        let d = tempfile::tempdir().unwrap();
        let mut raw = encoded(&source_tag(), Version::Id3v23, false);
        raw[10] = b'?';
        let tags = SourceTags::read(&mp3_with(d.path(), &raw, b""))
            .unwrap()
            .unwrap();
        // The list cannot be walked, so the tag is kept as it is.
        assert_eq!(tags.v2, raw);
    }

    #[test]
    fn id3v1_only_files_keep_their_tag() {
        let mut v1 = [0u8; V1_LEN];
        v1[..3].copy_from_slice(b"TAG");
        v1[3..8].copy_from_slice(b"Title");
        let d = tempfile::tempdir().unwrap();
        let tags = SourceTags::read(&mp3_with(d.path(), b"", &v1))
            .unwrap()
            .unwrap();
        assert_eq!(tags.decode().0.title(), Some("Title"));
        let mut stream = vec![1, 2, 3];
        tags.wrap_mp3(&mut stream);
        assert!(stream.starts_with(b"ID3") && stream.ends_with(&v1));
    }

    #[test]
    fn untagged_truncated_and_other_files_have_no_tags() {
        let d = tempfile::tempdir().unwrap();
        let raw = encoded(&source_tag(), Version::Id3v24, false);
        assert!(SourceTags::read(&mp3_with(d.path(), b"", b""))
            .unwrap()
            .is_none());
        assert!(SourceTags::read(&mp3_with(d.path(), &raw[..100], b""))
            .unwrap()
            .is_none());
        let wav = d.path().join("a.wav");
        std::fs::write(&wav, &raw).unwrap();
        assert!(SourceTags::read(&wav).unwrap().is_none());
    }

    #[cfg(feature = "mp3")]
    #[test]
    fn album_run_copies_tags_from_mp3_to_mp3() {
        let d = tempfile::tempdir().unwrap();
        let tone: Vec<f32> = (0..48_000 * 4)
            .map(|i| 0.2 * (i as f32 * 0.05).sin())
            .collect();
        let o = EncodeOptions {
            format: OutputFormat::Mp3,
            depth: BitDepth::B24,
            dither: false,
            mp3_kbps: 192,
        };
        let input = d.path().join("01_a.mp3");
        crate::encode::write(&input, &Audio::new(48_000, vec![tone.clone(), tone]), &o).unwrap();
        let raw = encoded(&source_tag(), Version::Id3v23, false);
        let stream = std::fs::read(&input).unwrap();
        std::fs::write(&input, [raw, stream].concat()).unwrap();
        let p = crate::Preset {
            output_format: "mp3".into(),
            ..crate::Preset::default()
        };
        let opts = crate::AlbumOptions {
            concat: false,
            dry_run: false,
        };
        let out = d.path().join("out");
        let rep = crate::master_album(d.path(), &out, &p, &opts, |_, _, _| {}).unwrap();
        assert_eq!(rep.tracks[0].metadata.as_ref().unwrap().pictures, 2);
        let got = Tag::read_from_path(out.join("01_a.mp3")).unwrap();
        assert_eq!(got.pictures().next().unwrap().data, PNG);
        assert!(audio::read(&out.join("01_a.mp3")).unwrap().frames() > 48_000 * 3);

        // Turned off: the output is plain audio without any tag.
        let p = crate::Preset {
            keep_metadata: false,
            ..p
        };
        let bare = d.path().join("bare");
        let rep = crate::master_album(d.path(), &bare, &p, &opts, |_, _, _| {}).unwrap();
        assert_eq!(rep.tracks[0].metadata, None);
        assert!(Tag::read_from_path(bare.join("01_a.mp3")).is_err());
    }
}
