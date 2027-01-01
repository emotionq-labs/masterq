//! Output encoders: WAV (hound), FLAC (flac-codec, MIT/Apache-2.0) and optional MP3 (LAME, LGPL-3.0).
use crate::audio::{self, Audio, BitDepth};
use crate::error::{Error, Result};
use crate::tags::{MetadataReport, SourceTags};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    Wav,
    Flac,
    Mp3,
}

impl OutputFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "wav" => Some(Self::Wav),
            "flac" => Some(Self::Flac),
            "mp3" => Some(Self::Mp3),
            _ => None,
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Mp3 => "mp3",
        }
    }
}

/// Whether this build can write MP3 (compiled with the `mp3` feature).
pub const MP3_AVAILABLE: bool = cfg!(feature = "mp3");

pub struct EncodeOptions {
    pub format: OutputFormat,
    pub depth: BitDepth,
    pub dither: bool,
    pub mp3_kbps: u32,
}

pub fn write(path: &Path, audio: &Audio, o: &EncodeOptions) -> Result<()> {
    write_with_tags(path, audio, o, None).map(|_| ())
}

/// Like [`write`], and also store the source file's metadata. Reports what was carried over.
///
/// The file is finished in a temporary folder and then moved to `path`. Writing in place is unreliable in
/// folders that a cloud client syncs (OneDrive, iCloud, ...), and a failure would destroy the previous file.
pub fn write_with_tags(
    path: &Path,
    audio: &Audio,
    o: &EncodeOptions,
    tags: Option<&SourceTags>,
) -> Result<Option<MetadataReport>> {
    let failed = |e: &dyn std::fmt::Display| Error::Encode(format!("{}: {e}", path.display()));
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(parent).map_err(|e| failed(&e))?;
    let dir = tempfile::tempdir().map_err(|e| failed(&e))?;
    let done = dir.path().join("out");
    let report = encode(&done, audio, o, tags).map_err(|e| match e {
        Error::Encode(m) => failed(&m),
        e => failed(&e),
    })?;
    retry(|| move_into_place(&done, parent, path)).map_err(|e| failed(&e))?;
    Ok(report)
}

/// Replace `to` with the finished file `from` in one step.
fn move_into_place(from: &Path, parent: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    // Usually another drive: copy next to the target first, so that the last step is still a rename.
    let near = tempfile::Builder::new()
        .prefix(".masterq-")
        .tempdir_in(parent)?;
    let copy = near.path().join("out");
    std::fs::copy(from, &copy)?;
    std::fs::rename(&copy, to)
}

/// Repeat a step that failed because another program, such as a cloud client, was busy with the file.
fn retry(mut step: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    use std::io::ErrorKind::{ResourceBusy, TimedOut};
    for wait_ms in [250, 1000, 3000] {
        match step() {
            Err(e)
                if matches!(e.kind(), TimedOut | ResourceBusy)
                    // ERROR_SHARING_VIOLATION
                    || (cfg!(windows) && e.raw_os_error() == Some(32)) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(wait_ms))
            }
            result => return result,
        }
    }
    step()
}

fn encode(
    path: &Path,
    audio: &Audio,
    o: &EncodeOptions,
    tags: Option<&SourceTags>,
) -> Result<Option<MetadataReport>> {
    match o.format {
        OutputFormat::Wav => {
            audio::write_wav(path, audio, o.depth, o.dither)?;
            tags.map(|t| t.append_to_wav(path)).transpose()
        }
        OutputFormat::Flac => write_flac(path, audio, o, tags),
        OutputFormat::Mp3 => write_mp3(path, audio, o.mp3_kbps, tags),
    }
}

fn write_flac(
    path: &Path,
    audio: &Audio,
    o: &EncodeOptions,
    tags: Option<&SourceTags>,
) -> Result<Option<MetadataReport>> {
    use flac_codec::encode::{FlacChannelWriter, Options};
    let depth = match o.depth {
        BitDepth::B16 => BitDepth::B16,
        // FLAC is integer PCM: 32-bit float requests fall back to 24-bit.
        _ => BitDepth::B24,
    };
    let bits = if depth == BitDepth::B16 { 16 } else { 24 };
    let nch = audio.channels.len();
    let inter = audio::quantize(audio, depth, o.dither);
    // de-interleave into per-channel i32 planes
    let mut planes: Vec<Vec<i32>> = vec![Vec::with_capacity(audio.frames()); nch];
    for (i, v) in inter.into_iter().enumerate() {
        planes[i % nch].push(v);
    }
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let err = |e: flac_codec::Error| Error::Encode(format!("flac: {e}"));
    let mut options = Options::default().overwrite().no_seektable();
    let report = tags.map(|t| {
        let (comment, pictures, report) = t.to_flac();
        options.add_block(comment).add_blocks(pictures);
        report
    });
    let mut w = FlacChannelWriter::create(path, options, audio.sample_rate, bits, nch as u8, None)
        .map_err(err)?;
    let n = audio.frames();
    let step = 1 << 16;
    let mut off = 0;
    while off < n {
        let end = (off + step).min(n);
        let chunk: Vec<&[i32]> = planes.iter().map(|p| &p[off..end]).collect();
        w.write(chunk).map_err(err)?;
        off = end;
    }
    w.finalize().map_err(err)?;
    Ok(report)
}

#[cfg(not(feature = "mp3"))]
fn write_mp3(
    _path: &Path,
    _audio: &Audio,
    _kbps: u32,
    _tags: Option<&SourceTags>,
) -> Result<Option<MetadataReport>> {
    Err(Error::Encode(
        "this build has no MP3 support; rebuild with `--features mp3` (links LAME, LGPL-3.0) or use --format flac|wav".into(),
    ))
}

#[cfg(feature = "mp3")]
fn write_mp3(
    path: &Path,
    audio: &Audio,
    kbps: u32,
    tags: Option<&SourceTags>,
) -> Result<Option<MetadataReport>> {
    use mp3lame_encoder::{Bitrate, Builder, DualPcm, FlushGap, MonoPcm};
    let err = |m: &str, e: String| Error::Encode(format!("mp3 {m}: {e}"));
    let nch = audio.channels.len();
    if nch > 2 {
        return Err(Error::Encode("MP3 supports mono or stereo only".into()));
    }
    let br = match kbps {
        96 => Bitrate::Kbps96,
        128 => Bitrate::Kbps128,
        160 => Bitrate::Kbps160,
        192 => Bitrate::Kbps192,
        224 => Bitrate::Kbps224,
        256 => Bitrate::Kbps256,
        320 => Bitrate::Kbps320,
        other => {
            return Err(Error::Encode(format!(
                "unsupported mp3 bitrate {other}; use 96|128|160|192|224|256|320"
            )))
        }
    };
    let mut b =
        Builder::new().ok_or_else(|| Error::Encode("mp3: cannot create LAME encoder".into()))?;
    b.set_num_channels(nch as u8)
        .map_err(|e| err("channels", format!("{e:?}")))?;
    b.set_sample_rate(audio.sample_rate)
        .map_err(|e| err("sample rate", format!("{e:?}")))?;
    b.set_brate(br)
        .map_err(|e| err("bitrate", format!("{e:?}")))?;
    b.set_quality(mp3lame_encoder::Quality::Best)
        .map_err(|e| err("quality", format!("{e:?}")))?;
    let mut enc = b.build().map_err(|e| err("build", format!("{e:?}")))?;
    // Hard-clip protection: MP3 decoders can overshoot, so inputs are clamped to full scale.
    let clamp = |v: &[f32]| v.iter().map(|s| s.clamp(-1.0, 1.0)).collect::<Vec<f32>>();
    let mut out: Vec<u8> =
        Vec::with_capacity(mp3lame_encoder::max_required_buffer_size(audio.frames()));
    if nch == 1 {
        let m = clamp(&audio.channels[0]);
        enc.encode_to_vec(MonoPcm(&m), &mut out)
            .map_err(|e| err("encode", format!("{e:?}")))?;
    } else {
        let (l, r) = (clamp(&audio.channels[0]), clamp(&audio.channels[1]));
        enc.encode_to_vec(
            DualPcm {
                left: &l,
                right: &r,
            },
            &mut out,
        )
        .map_err(|e| err("encode", format!("{e:?}")))?;
    }
    // Pads the last frame, so the end of the audio is not lost.
    enc.flush_to_vec::<FlushGap>(&mut out)
        .map_err(|e| err("flush", format!("{e:?}")))?;
    // LAME starts the stream with an empty frame reserved for its info tag. The tag holds the encoder
    // delay and padding; without it players start the track about 50 ms late.
    let mut tag = Vec::with_capacity(enc.lame_tag_size());
    if enc.lame_tag_encode_to_vec(&mut tag).is_some() && tag.len() <= out.len() {
        out[..tag.len()].copy_from_slice(&tag);
    }
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let report = tags.map(|t| t.wrap_mp3(&mut out));
    std::fs::write(path, out)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error as IoError, ErrorKind};

    fn options(format: OutputFormat) -> EncodeOptions {
        EncodeOptions {
            format,
            depth: BitDepth::B16,
            dither: false,
            mp3_kbps: 1, // not a valid bitrate
        }
    }

    #[test]
    fn output_replaces_the_old_file_and_leaves_nothing_else() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("new/a.wav");
        let o = options(OutputFormat::Wav);
        write(&p, &Audio::silence(8000, 1, 800), &o).unwrap();
        write(&p, &Audio::silence(8000, 1, 400), &o).unwrap();
        assert_eq!(audio::read(&p).unwrap().frames(), 400);
        assert_eq!(std::fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn a_failed_write_keeps_the_old_file_and_names_it() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("a.mp3");
        std::fs::write(&p, b"old").unwrap();
        let e = write(
            &p,
            &Audio::silence(8000, 1, 800),
            &options(OutputFormat::Mp3),
        );
        assert!(e.unwrap_err().to_string().contains("a.mp3"));
        assert_eq!(std::fs::read(&p).unwrap(), b"old");
    }

    #[test]
    fn only_a_busy_file_is_tried_again() {
        let mut calls = 0;
        retry(|| {
            calls += 1;
            match calls {
                1 => Err(IoError::from(ErrorKind::TimedOut)),
                _ => Ok(()),
            }
        })
        .unwrap();
        assert_eq!(calls, 2);
        let mut calls = 0;
        let e = retry(|| {
            calls += 1;
            Err(IoError::from(ErrorKind::PermissionDenied))
        });
        assert_eq!((e.is_err(), calls), (true, 1));
    }
}
