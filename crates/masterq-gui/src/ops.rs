//! GUI-independent operations. The Tauri commands in `lib.rs` are thin wrappers around these so
//! the behaviour can be unit-tested without a window.
use masterq_core::pipeline::{list_tracks, to_rate, TrackReport, WAVEFORM_BINS};
use masterq_core::{
    analysis::analyze_with_progress, audio, encode, master_album, master_track, recommend,
    recommend_album, AlbumOptions, Analysis, BitDepth, EncodeOptions, Error, Goal, Note,
    OutputFormat, Preset, Recommendation, SourceTags,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, Failure>;

/// Why an operation failed. The frontend has a translated sentence per kind (`error.<kind>` in
/// `ui/messages.js`); the detail is a path or a technical message and stays as it is.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum Failure {
    MissingPath(String),
    NoAudio(String),
    SameFolder,
    OutputExists(String),
    Silent,
    MixedFormats,
    Io(String),
    Decode(String),
    Encode(String),
    Other(String),
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        match e {
            Error::NoAudio(dir) => Self::NoAudio(dir),
            Error::Silent => Self::Silent,
            Error::MixedFormats => Self::MixedFormats,
            Error::Io(e) => Self::Io(e.to_string()),
            Error::Decode(m) => Self::Decode(m),
            Error::Encode(m) => Self::Encode(m),
            e => Self::Other(e.to_string()),
        }
    }
}

fn missing(path: &Path) -> Failure {
    Failure::MissingPath(path.display().to_string())
}

#[derive(Serialize)]
pub struct Capabilities {
    pub version: &'static str,
    pub mp3: bool,
    pub presets: Vec<Preset>,
}

pub fn capabilities() -> Capabilities {
    Capabilities {
        version: env!("CARGO_PKG_VERSION"),
        mp3: encode::MP3_AVAILABLE,
        presets: Preset::builtin_names()
            .iter()
            .filter_map(|n| Preset::builtin(n))
            .collect(),
    }
}

/// Audio files for a path: the file itself, or every track in a folder (album order).
fn files_for(path: &Path) -> Res<Vec<PathBuf>> {
    let files = if path.is_dir() {
        list_tracks(path)?
    } else if path.is_file() {
        vec![path.to_path_buf()]
    } else {
        return Err(missing(path));
    };
    if files.is_empty() {
        return Err(Failure::NoAudio(path.display().to_string()));
    }
    Ok(files)
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Progress of `load_path` over all files.
#[derive(Serialize, Clone)]
pub struct LoadProgress {
    /// Finished share of the whole load, 0 to 1. Never decreases.
    pub fraction: f64,
    /// The file being read, counting from 1.
    pub index: usize,
    pub total: usize,
    pub file: String,
}

/// Share of a file's load time spent decoding; the analysis takes the rest.
const DECODE_SHARE: f64 = 0.15;
/// Smallest step worth redrawing. Decoding alone reports thousands of packets per file.
const PROGRESS_STEP: f64 = 0.005;

/// Analysis and drawing peaks of every file.
pub fn analyze_path(
    path: &Path,
    mut progress: impl FnMut(LoadProgress),
) -> Res<(Vec<Analysis>, Vec<Vec<f32>>)> {
    let files = files_for(path)?;
    // Files count by size, so a long track moves the progress further than a short one.
    let sizes: Vec<f64> = files
        .iter()
        .map(|f| std::fs::metadata(f).map_or(1.0, |m| m.len().max(1) as f64))
        .collect();
    let all: f64 = sizes.iter().sum();
    let mut done = 0.0;
    let mut out = (Vec::new(), Vec::new());
    for (i, (f, size)) in files.iter().zip(&sizes).enumerate() {
        let name = file_name(f);
        let mut last = f64::NEG_INFINITY;
        let mut report = |share: f64| {
            let fraction = ((done + size * share) / all).min(1.0);
            if fraction - last >= PROGRESS_STEP || share >= 1.0 {
                last = fraction;
                progress(LoadProgress {
                    fraction,
                    index: i + 1,
                    total: files.len(),
                    file: name.clone(),
                });
            }
        };
        report(0.0);
        let a = audio::read_with_progress(f, |p| report(p * DECODE_SHARE))?;
        let analysis = analyze_with_progress(&a, &name, |p| {
            report(DECODE_SHARE + (1.0 - DECODE_SHARE) * p)
        })?;
        report(1.0);
        out.0.push(analysis);
        out.1.push(a.waveform(WAVEFORM_BINS));
        done += size;
    }
    Ok(out)
}

/// A decoded track for playback: `u32` sample rate, channels and frames, then one `i16` plane per channel,
/// all little endian. Core decodes it, so it lines up with the waveform in every format.
pub fn pcm(path: &Path) -> Res<Vec<u8>> {
    let a = audio::read(path)?;
    let mut out = Vec::with_capacity(12 + a.frames() * a.channels.len() * 2);
    for n in [a.sample_rate as usize, a.channels.len(), a.frames()] {
        out.extend(
            u32::try_from(n)
                .map_err(|e| Failure::Other(e.to_string()))?
                .to_le_bytes(),
        );
    }
    for &s in a.channels.iter().flatten() {
        out.extend(((s * 32768.0).round() as i16).to_le_bytes()); // `as` saturates
    }
    Ok(out)
}

/// A [`Recommendation`] with structured notes, which the frontend shows in the chosen language.
#[derive(Serialize)]
pub struct Advice {
    pub preset: Preset,
    pub reasons: Vec<Note>,
    pub warnings: Vec<Note>,
}

impl From<Recommendation> for Advice {
    fn from(r: Recommendation) -> Self {
        Self {
            preset: r.preset,
            reasons: r.reasons,
            warnings: r.warnings,
        }
    }
}

/// One recommendation per goal.
#[derive(Serialize)]
pub struct Recommendations {
    pub streaming: Advice,
    pub balanced: Advice,
    pub loud: Advice,
}

#[derive(Serialize)]
pub struct Loaded {
    pub analysis: Vec<Analysis>,
    /// Full path per track, in the order of `analysis`.
    pub paths: Vec<PathBuf>,
    /// Peaks per track (0 to 1), in the order of `analysis`.
    pub waveforms: Vec<Vec<f32>>,
    pub recommendations: Recommendations,
}

/// Analyze a path and recommend settings for every goal. Decoding and measuring is the slow part
/// and the rules are cheap, so switching the goal later needs no second pass over the audio.
pub fn load_path(path: &Path, progress: impl FnMut(LoadProgress)) -> Res<Loaded> {
    let (analysis, waveforms) = analyze_path(path, progress)?;
    let rec = |goal| {
        Advice::from(match analysis.as_slice() {
            [one] => recommend(one, goal),
            many => recommend_album(many, goal),
        })
    };
    let recommendations = Recommendations {
        streaming: rec(Goal::Streaming),
        balanced: rec(Goal::Balanced),
        loud: rec(Goal::Loud),
    };
    Ok(Loaded {
        analysis,
        paths: files_for(path)?,
        waveforms,
        recommendations,
    })
}

#[derive(Serialize)]
pub struct MasterResult {
    pub output_dir: String,
    /// The written file per track, in the order of `tracks`; empty for a dry run.
    pub outputs: Vec<PathBuf>,
    pub tracks: Vec<TrackReport>,
    /// Peaks of the mastered tracks (0 to 1), in the order of `tracks`.
    pub waveforms: Vec<Vec<f32>>,
    /// Album runs only.
    pub max_deviation_lu: Option<f64>,
    pub tolerance_lu: Option<f64>,
    pub sample_rate_hz: Option<u32>,
    pub concat_file: Option<String>,
    pub pass: bool,
}

pub struct MasterRequest {
    pub path: PathBuf,
    /// Defaults to a `mastered/` folder next to the input (never the input folder itself).
    pub out_dir: Option<PathBuf>,
    pub preset: Preset,
    pub concat: bool,
    pub dry_run: bool,
}

/// Master a file or an album folder. Originals are never modified: the output folder must differ
/// from the input folder, and a single-track output never replaces an existing file.
pub fn master_path(
    req: &MasterRequest,
    progress: impl FnMut(usize, usize, &str),
) -> Res<MasterResult> {
    let p = &req.preset;
    p.validate()?;
    let is_dir = req.path.is_dir();
    let input_dir = if is_dir {
        req.path.clone()
    } else {
        req.path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    };
    let out_dir = req.out_dir.clone().unwrap_or_else(|| {
        if is_dir {
            req.path.join("mastered")
        } else {
            input_dir.join("mastered")
        }
    });
    if same_dir(&out_dir, &input_dir) {
        return Err(Failure::SameFolder);
    }
    if is_dir {
        let rep = master_album(
            &req.path,
            &out_dir,
            p,
            &AlbumOptions {
                concat: req.concat,
                dry_run: req.dry_run,
            },
            progress,
        )?;
        let ext = OutputFormat::parse(&p.output_format)
            .unwrap_or(OutputFormat::Wav)
            .ext();
        let outputs = if req.dry_run {
            Vec::new()
        } else {
            rep.tracks
                .iter()
                .map(|t| {
                    let stem = Path::new(&t.file).file_stem().unwrap_or_default();
                    out_dir.join(format!("{}.{ext}", stem.to_string_lossy()))
                })
                .collect()
        };
        Ok(MasterResult {
            output_dir: out_dir.to_string_lossy().into(),
            outputs,
            max_deviation_lu: Some(rep.max_deviation_lu),
            tolerance_lu: Some(rep.tolerance_lu),
            sample_rate_hz: rep.sample_rate_hz,
            concat_file: rep.concat_file,
            pass: rep.pass,
            waveforms: rep.tracks.iter().map(|t| t.waveform.clone()).collect(),
            tracks: rep.tracks,
        })
    } else {
        master_single(&req.path, &out_dir, p, req.dry_run, progress)
    }
}

fn master_single(
    input: &Path,
    out_dir: &Path,
    p: &Preset,
    dry_run: bool,
    mut progress: impl FnMut(usize, usize, &str),
) -> Res<MasterResult> {
    if !input.is_file() {
        return Err(missing(input));
    }
    let fmt = OutputFormat::parse(&p.output_format).unwrap_or(OutputFormat::Wav);
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let out = out_dir.join(format!("{stem}.{}", fmt.ext()));
    if !dry_run && out.exists() {
        return Err(Failure::OutputExists(out.display().to_string()));
    }
    let name = file_name(input);
    progress(1, 1, &name);
    let target = (p.sample_rate != 0).then_some(p.sample_rate);
    let (a, from) = to_rate(audio::read(input)?, target)?;
    let (m, mut rep) = master_track(&a, p, &name)?;
    rep.resampled_from_hz = from;
    if !dry_run {
        let tags = SourceTags::read_for(input, p)?;
        rep.metadata = encode::write_with_tags(
            &out,
            &m,
            &EncodeOptions {
                format: fmt,
                depth: BitDepth::parse(&p.bit_depth).unwrap_or(BitDepth::B24),
                dither: p.dither,
                mp3_kbps: p.mp3_kbps,
            },
            tags.as_ref(),
        )?;
    }
    let pass = rep.pass;
    Ok(MasterResult {
        output_dir: out_dir.to_string_lossy().into(),
        outputs: if dry_run { Vec::new() } else { vec![out] },
        waveforms: vec![rep.waveform.clone()],
        tracks: vec![rep],
        max_deviation_lu: None,
        tolerance_lu: None,
        sample_rate_hz: None,
        concat_file: None,
        pass,
    })
}

/// Whether `exe` sits inside a macOS application bundle (`<name>.app/Contents/MacOS/<exe>`).
pub fn in_app_bundle(exe: &Path) -> bool {
    exe.parent().is_some_and(|dir| {
        dir.ends_with("Contents/MacOS")
            && dir
                .ancestors()
                .nth(2)
                .and_then(Path::extension)
                .is_some_and(|ext| ext == "app")
    })
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        // The output folder usually doesn't exist yet; compare lexically then.
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use masterq_core::{Audio, NoteKind};
    use std::collections::{BTreeMap, BTreeSet};

    fn write_tone(path: &Path, fs: u32, amp: f32) {
        let n = fs as usize * 4;
        let ch: Vec<f32> = (0..n)
            .map(|i| amp * (2.0 * std::f32::consts::PI * 330.0 * i as f32 / fs as f32).sin())
            .collect();
        audio::write_wav(
            path,
            &Audio::new(fs, vec![ch.clone(), ch]),
            BitDepth::B24,
            false,
        )
        .unwrap();
    }

    #[test]
    fn capabilities_lists_builtin_presets() {
        let c = capabilities();
        assert_eq!(c.mp3, cfg!(feature = "mp3"));
        assert!(c.presets.iter().any(|p| p.name == "streaming"));
    }

    #[test]
    fn only_an_app_bundle_counts_as_installed() {
        for (exe, want) in [
            ("/Applications/MasterQ.app/Contents/MacOS/masterq-gui", true),
            ("/repo/target/debug/masterq-gui", false),
            ("/repo/target/release/masterq-gui", false),
            ("/repo/Contents/MacOS/masterq-gui", false),
            ("masterq-gui", false),
        ] {
            assert_eq!(in_app_bundle(Path::new(exe)), want, "{exe}");
        }
    }

    #[test]
    fn load_analyzes_and_recommends_for_every_goal() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.wav");
        write_tone(&f, 44100, 0.2);
        let l = load_path(&f, |_| {}).unwrap();
        assert_eq!(l.analysis.len(), 1);
        assert_eq!(l.paths, std::slice::from_ref(&f));
        assert!(l.waveforms[0].iter().all(|&p| (p - 0.2).abs() < 0.01));
        let r = &l.recommendations;
        for (rec, goal) in [
            (&r.streaming, Goal::Streaming),
            (&r.balanced, Goal::Balanced),
            (&r.loud, Goal::Loud),
        ] {
            rec.preset.validate().unwrap();
            assert!(!rec.reasons.is_empty());
            // A plain tone needs no limiting, so no goal is capped.
            assert_eq!(rec.preset.target_lufs, goal.lufs());
        }
        assert!(load_path(&d.path().join("missing.wav"), |_| {}).is_err());

        write_tone(&d.path().join("b.wav"), 44100, 0.1);
        let mut seen = Vec::new();
        let album = load_path(d.path(), |p| seen.push(p)).unwrap();
        assert_eq!(album.analysis.len(), 2);
        assert_eq!(album.recommendations.loud.preset.name, "recommended-album");
        assert!(seen.windows(2).all(|w| w[0].fraction <= w[1].fraction));
        assert_eq!(seen.last().unwrap().fraction, 1.0);
        // Equal files: the first one ends halfway, and the line also moves within a file.
        let first: Vec<_> = seen.iter().filter(|p| p.index == 1).collect();
        assert!(first.len() > 5);
        assert!((first.last().unwrap().fraction - 0.5).abs() < 0.01);
        assert!(seen.iter().all(|p| p.total == 2));
    }

    #[test]
    fn pcm_is_planar_with_a_header() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.wav");
        let a = Audio::new(8000, vec![vec![0.0, 0.5, -1.0], vec![0.25, 0.0, 1.0]]);
        audio::write_wav(&f, &a, BitDepth::F32, false).unwrap();
        let out = pcm(&f).unwrap();
        let header: Vec<u32> = out[..12]
            .chunks(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        assert_eq!(header, [8000, 2, 3]);
        let samples: Vec<i16> = out[12..]
            .chunks(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        assert_eq!(samples, [0, 16384, -32768, 8192, 0, 32767]);
    }

    #[test]
    fn master_single_is_non_destructive() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.wav");
        write_tone(&f, 44100, 0.2);
        let before = std::fs::read(&f).unwrap();
        let req = MasterRequest {
            path: f.clone(),
            out_dir: None,
            preset: Preset::default(),
            concat: false,
            dry_run: false,
        };
        let res = master_path(&req, |_, _, _| {}).unwrap();
        assert!(res.pass);
        assert_eq!(res.outputs, [d.path().join("mastered/a.wav")]);
        assert!(res.outputs[0].exists());
        assert_eq!(std::fs::read(&f).unwrap(), before);
        // A second run must not replace the earlier output.
        assert!(matches!(
            master_path(&req, |_, _, _| {}),
            Err(Failure::OutputExists(_))
        ));
        // Writing into the input folder is refused.
        let bad = MasterRequest {
            out_dir: Some(d.path().to_path_buf()),
            ..req
        };
        assert!(matches!(
            master_path(&bad, |_, _, _| {}),
            Err(Failure::SameFolder)
        ));
    }

    #[test]
    fn master_album_reports_progress_and_concat() {
        let d = tempfile::tempdir().unwrap();
        write_tone(&d.path().join("01_a.wav"), 44100, 0.1);
        write_tone(&d.path().join("02_b.wav"), 48000, 0.3);
        let req = MasterRequest {
            path: d.path().to_path_buf(),
            out_dir: None,
            preset: Preset::default(),
            concat: true,
            dry_run: false,
        };
        let mut seen = Vec::new();
        let res = master_path(&req, |i, n, name| seen.push((i, n, name.to_string()))).unwrap();
        assert_eq!(seen.len(), 2);
        assert_eq!(res.tracks.len(), 2);
        assert!(res.waveforms.iter().all(|w| w.len() == WAVEFORM_BINS));
        assert_eq!(res.outputs.len(), 2);
        assert!(res.outputs.iter().all(|p| p.exists()));
        // The quieter track was raised.
        assert!(res.waveforms[0][100] > 0.15);
        assert_eq!(res.sample_rate_hz, Some(48000));
        assert!(res.concat_file.is_some());
        assert!(res.max_deviation_lu.unwrap() <= res.tolerance_lu.unwrap());
    }

    /// Text after every `start` up to the next quote.
    fn quoted<'a>(src: &'a str, start: &'a str) -> impl Iterator<Item = &'a str> {
        src.split(start)
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
    }

    #[test]
    fn every_text_is_translated() {
        let html = include_str!("../ui/index.html");
        let app = include_str!("../ui/app.js");
        let updater = include_str!("../ui/updater.js");
        let source = include_str!("../ui/messages.js");
        let (head, json) = source.split_once("const MESSAGES = ").unwrap();
        let json = json.trim_end().trim_end_matches(';');
        let messages: BTreeMap<String, Vec<String>> = serde_json::from_str(json).unwrap();
        // A repeated key would silently replace the first one.
        assert_eq!(json.matches("\": [").count(), messages.len());

        let languages: Vec<&str> = quoted(head.split_once("LANGUAGES = ").unwrap().1, "\"")
            .step_by(2)
            .collect();
        assert_eq!(languages, ["en", "ko", "zh-CN", "zh-TW", "ja"]);
        for l in &languages {
            assert!(html.contains(&format!("<option value=\"{l}\" lang")), "{l}");
        }

        // Same placeholders in every language.
        let placeholders = |text: &str| -> BTreeSet<String> {
            text.split('{')
                .skip(1)
                .map(|p| p.split('}').next().unwrap().to_string())
                .collect()
        };
        for (key, texts) in &messages {
            assert_eq!(texts.len(), languages.len(), "{key}");
            for text in texts {
                assert!(!text.trim().is_empty(), "{key}");
                assert_eq!(placeholders(text), placeholders(&texts[0]), "{key}: {text}");
            }
        }

        // Every key in use has a message.
        let has = |key: &str| assert!(messages.contains_key(key), "no message {key}");
        quoted(html, "data-i18n=\"").for_each(has);
        quoted(html, "data-i18n-label=\"").for_each(has);
        for js in [app, updater] {
            quoted(js, " t(\"")
                .chain(quoted(js, "(t(\""))
                .chain(quoted(js, "[t(\""))
                .chain(quoted(js, "i18n: \""))
                .for_each(has);
        }
        let (_, groups) = app.split_once("const GROUPS = ").unwrap();
        for name in quoted(groups.split_once("\n];").unwrap().0, "[\"") {
            let keys = [format!("group.{name}"), format!("field.{name}")];
            assert!(keys.iter().any(|k| messages.contains_key(k)), "{name}");
        }
        for &kind in NoteKind::ALL {
            let name = serde_json::to_value(kind).unwrap();
            let key = format!("note.{}", name.as_str().unwrap());
            has(&key);
            assert_eq!(messages[&key][0], kind.template());
        }
        let text = String::new;
        for failure in [
            Failure::MissingPath(text()),
            Failure::NoAudio(text()),
            Failure::SameFolder,
            Failure::OutputExists(text()),
            Failure::Silent,
            Failure::MixedFormats,
            Failure::Io(text()),
            Failure::Decode(text()),
            Failure::Encode(text()),
            Failure::Other(text()),
        ] {
            let v = serde_json::to_value(failure).unwrap();
            has(&format!("error.{}", v["kind"].as_str().unwrap()));
        }

        // And every message is used; these prefixes are completed at run time.
        let dynamic = ["note.", "error.", "group.", "field.", "goal."];
        for key in messages.keys() {
            let literal = format!("\"{key}\"");
            assert!(
                dynamic.iter().any(|p| key.starts_with(p))
                    || [html, app, updater].iter().any(|s| s.contains(&literal)),
                "unused message {key}"
            );
        }
    }
}
