//! GUI-independent operations. The Tauri commands in `lib.rs` are thin wrappers around these so
//! the behaviour can be unit-tested without a window.
use masterq_core::pipeline::{list_tracks, to_rate, TrackReport};
use masterq_core::{
    analyze, audio, encode, master_album, master_track, recommend, recommend_album, AlbumOptions,
    Analysis, BitDepth, EncodeOptions, Goal, OutputFormat, Preset, Recommendation, SourceTags,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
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
        list_tracks(path).map_err(err)?
    } else if path.is_file() {
        vec![path.to_path_buf()]
    } else {
        return Err(format!("{} does not exist", path.display()));
    };
    if files.is_empty() {
        return Err(format!("no audio files in {}", path.display()));
    }
    Ok(files)
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn analyze_path(path: &Path) -> Res<Vec<Analysis>> {
    files_for(path)?
        .iter()
        .map(|f| analyze(&audio::read(f).map_err(err)?, &file_name(f)).map_err(err))
        .collect()
}

/// One recommendation per goal.
#[derive(Serialize)]
pub struct Recommendations {
    pub streaming: Recommendation,
    pub balanced: Recommendation,
    pub loud: Recommendation,
}

#[derive(Serialize)]
pub struct Loaded {
    pub analysis: Vec<Analysis>,
    pub recommendations: Recommendations,
}

/// Analyze a path and recommend settings for every goal. Decoding and measuring is the slow part
/// and the rules are cheap, so switching the goal later needs no second pass over the audio.
pub fn load_path(path: &Path) -> Res<Loaded> {
    let analysis = analyze_path(path)?;
    let rec = |goal| match analysis.as_slice() {
        [one] => recommend(one, goal),
        many => recommend_album(many, goal),
    };
    let recommendations = Recommendations {
        streaming: rec(Goal::Streaming),
        balanced: rec(Goal::Balanced),
        loud: rec(Goal::Loud),
    };
    Ok(Loaded {
        analysis,
        recommendations,
    })
}

#[derive(Serialize)]
pub struct MasterResult {
    pub output_dir: String,
    pub tracks: Vec<TrackReport>,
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
    p.validate().map_err(err)?;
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
        return Err(
            "output folder must differ from the input folder (originals are never overwritten)"
                .into(),
        );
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
        )
        .map_err(err)?;
        Ok(MasterResult {
            output_dir: out_dir.to_string_lossy().into(),
            max_deviation_lu: Some(rep.max_deviation_lu),
            tolerance_lu: Some(rep.tolerance_lu),
            sample_rate_hz: rep.sample_rate_hz,
            concat_file: rep.concat_file,
            pass: rep.pass,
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
        return Err(format!("{} does not exist", input.display()));
    }
    let fmt = OutputFormat::parse(&p.output_format).unwrap_or(OutputFormat::Wav);
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let out = out_dir.join(format!("{stem}.{}", fmt.ext()));
    if !dry_run && out.exists() {
        return Err(format!(
            "{} already exists; choose another output folder",
            out.display()
        ));
    }
    let name = file_name(input);
    progress(1, 1, &name);
    let target = (p.sample_rate != 0).then_some(p.sample_rate);
    let (a, from) = to_rate(audio::read(input).map_err(err)?, target).map_err(err)?;
    let (m, mut rep) = master_track(&a, p, &name).map_err(err)?;
    rep.resampled_from_hz = from;
    if !dry_run {
        let tags = SourceTags::read(input).map_err(err)?;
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
        )
        .map_err(err)?;
    }
    let pass = rep.pass;
    Ok(MasterResult {
        output_dir: out_dir.to_string_lossy().into(),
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
    use masterq_core::Audio;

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
        assert!(!c.mp3);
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
        let l = load_path(&f).unwrap();
        assert_eq!(l.analysis.len(), 1);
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
        assert!(load_path(&d.path().join("missing.wav")).is_err());

        write_tone(&d.path().join("b.wav"), 44100, 0.1);
        let album = load_path(d.path()).unwrap();
        assert_eq!(album.analysis.len(), 2);
        assert_eq!(album.recommendations.loud.preset.name, "recommended-album");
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
        assert!(d.path().join("mastered/a.wav").exists());
        assert_eq!(std::fs::read(&f).unwrap(), before);
        // A second run must not replace the earlier output.
        assert!(master_path(&req, |_, _, _| {}).is_err());
        // Writing into the input folder is refused.
        let bad = MasterRequest {
            out_dir: Some(d.path().to_path_buf()),
            ..req
        };
        assert!(master_path(&bad, |_, _, _| {}).is_err());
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
        assert_eq!(res.sample_rate_hz, Some(48000));
        assert!(res.concat_file.is_some());
        assert!(res.max_deviation_lu.unwrap() <= res.tolerance_lu.unwrap());
    }
}
