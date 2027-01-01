use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use masterq_core::{
    analyze, audio, encode, master_album, master_track, measure, pipeline::to_rate, recommend,
    recommend_album, AlbumOptions, BitDepth, EncodeOptions, Goal, OutputFormat, Preset, SourceTags,
    TrackReport,
};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "masterq",
    version,
    about = "Cross-platform music mastering CLI (AI Native)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Parser, Clone)]
struct Common {
    /// Built-in preset name (streaming|loud|warm) or path to a YAML preset
    #[arg(long, default_value = "streaming")]
    preset: String,
    /// Override target integrated loudness (LUFS)
    #[arg(long, allow_hyphen_values = true)]
    lufs: Option<f64>,
    /// Override true-peak ceiling (dBTP)
    #[arg(long, allow_hyphen_values = true)]
    tp: Option<f64>,
    /// Output format: wav | flac | mp3 (mp3 needs a build with the `mp3` feature)
    #[arg(long)]
    format: Option<String>,
    /// MP3 bitrate in kbps (96|128|160|192|224|256|320)
    #[arg(long)]
    mp3_kbps: Option<u32>,
    /// Do not copy cover art and tags from MP3 sources
    #[arg(long)]
    no_metadata: bool,
    /// Output sample rate in Hz (default: keep each input's rate; `album --concat` with mixed
    /// rates converts to the highest one)
    #[arg(long)]
    sample_rate: Option<u32>,
    /// Emit machine-readable JSON on stdout
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand)]
enum Cmd {
    /// Master a single file (non-destructive; writes WAV)
    Track {
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long)]
        overwrite: bool,
        /// Measure and report only; write nothing
        #[arg(long)]
        dry_run: bool,
        #[command(flatten)]
        c: Common,
    },
    /// Master every audio file in a folder as an album
    Album {
        dir: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Silence between tracks (seconds) for --concat
        #[arg(long)]
        gap: Option<f64>,
        /// Allowed inter-track loudness deviation (LU)
        #[arg(long)]
        match_tol: Option<f64>,
        /// Also write one continuous album file with gaps
        #[arg(long)]
        concat: bool,
        /// Measure and report only; write nothing
        #[arg(long)]
        dry_run: bool,
        #[command(flatten)]
        c: Common,
    },
    /// Measure loudness without modifying anything
    Analyze {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Analyze audio and recommend mastering parameters (rule-based, with reasons)
    Recommend {
        /// File or album folder
        path: PathBuf,
        /// streaming (-14 LUFS) | balanced (-12) | loud (-10)
        #[arg(long, default_value = "streaming")]
        goal: String,
        /// Save the recommended preset as YAML (use later with --preset <file>)
        #[arg(long)]
        save: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect presets
    Preset {
        #[command(subcommand)]
        sub: PresetCmd,
    },
}

#[derive(Subcommand)]
enum PresetCmd {
    List,
    Show {
        name: String,
    },
    Validate {
        file: PathBuf,
    },
    /// Print a YAML template to stdout
    Init,
}

fn load_preset(c: &Common) -> Result<Preset> {
    let mut p = if let Some(b) = Preset::builtin(&c.preset) {
        b
    } else {
        Preset::load(Path::new(&c.preset)).with_context(|| format!("preset '{}'", c.preset))?
    };
    if let Some(l) = c.lufs {
        p.target_lufs = l;
    }
    if let Some(t) = c.tp {
        p.true_peak_dbtp = t;
    }
    if let Some(f) = &c.format {
        p.output_format = f.to_ascii_lowercase();
    }
    if let Some(k) = c.mp3_kbps {
        p.mp3_kbps = k;
    }
    if c.no_metadata {
        p.keep_metadata = false;
    }
    if let Some(r) = c.sample_rate {
        p.sample_rate = r;
    }
    p.validate()?;
    Ok(p)
}

/// Tell the user about source metadata the output format cannot hold.
fn warn_skipped_metadata(rep: &TrackReport) {
    if let Some(m) = rep.metadata.as_ref().filter(|m| !m.skipped.is_empty()) {
        eprintln!(
            "warning: {}: metadata not carried over: {}",
            rep.file,
            m.skipped.join(", ")
        );
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Track {
            input,
            output,
            overwrite,
            dry_run,
            c,
        } => {
            let p = load_preset(&c)?;
            let fmt = OutputFormat::parse(&p.output_format).unwrap_or(OutputFormat::Wav);
            let out = output.unwrap_or_else(|| {
                let dir = if overwrite {
                    input.parent().unwrap_or(Path::new(".")).to_path_buf()
                } else {
                    input.parent().unwrap_or(Path::new(".")).join("mastered")
                };
                dir.join(format!(
                    "{}.{}",
                    input.file_stem().unwrap().to_string_lossy(),
                    fmt.ext()
                ))
            });
            if out.exists() && !overwrite && !dry_run {
                bail!("{} exists; use --overwrite", out.display());
            }
            if out == input {
                bail!("output equals input; choose another path");
            }
            let target = (p.sample_rate != 0).then_some(p.sample_rate);
            let (a, from) = to_rate(audio::read(&input)?, target)?;
            let (m, mut rep) = master_track(&a, &p, &input.file_name().unwrap().to_string_lossy())?;
            rep.resampled_from_hz = from;
            if !dry_run {
                // Read before writing: --overwrite may replace a file that aliases the input.
                let tags = SourceTags::read_for(&input, &p)?;
                rep.metadata = encode::write_with_tags(
                    &out,
                    &m,
                    &EncodeOptions {
                        format: fmt,
                        depth: BitDepth::parse(&p.bit_depth).unwrap(),
                        dither: p.dither,
                        mp3_kbps: p.mp3_kbps,
                    },
                    tags.as_ref(),
                )?;
                warn_skipped_metadata(&rep);
            }
            if c.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"output": out, "dry_run": dry_run, "report": rep})
                    )?
                );
            } else {
                println!(
                    "{}: {:.1} -> {:.1} LUFS, TP {:.2} dBTP, gain {:+.2} dB  [{}]\n{} {}",
                    rep.file,
                    rep.before.integrated_lufs,
                    rep.after.integrated_lufs,
                    rep.after.true_peak_dbtp,
                    rep.gain_applied_db,
                    if rep.pass { "PASS" } else { "FAIL" },
                    if dry_run {
                        "(dry run, would write)"
                    } else {
                        "->"
                    },
                    out.display()
                );
            }
            if !rep.pass {
                std::process::exit(2);
            }
        }
        Cmd::Album {
            dir,
            output,
            gap,
            match_tol,
            concat,
            dry_run,
            c,
        } => {
            let mut p = load_preset(&c)?;
            if let Some(g) = gap {
                p.gap_secs = g;
            }
            if let Some(t) = match_tol {
                p.match_tolerance_lu = t;
            }
            let out = output.unwrap_or_else(|| dir.join("mastered"));
            let rep = master_album(
                &dir,
                &out,
                &p,
                &AlbumOptions { concat, dry_run },
                |i, n, name| eprintln!("[{i}/{n}] {name}"),
            )?;
            rep.tracks.iter().for_each(warn_skipped_metadata);
            if c.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"output_dir": out, "report": rep})
                    )?
                );
            } else {
                if let Some(r) = rep.sample_rate_hz {
                    println!("sample rate: {r} Hz");
                }
                for t in &rep.tracks {
                    println!(
                        "{:<40} {:>6.1} -> {:>6.1} LUFS  TP {:>6.2}  [{}]",
                        t.file,
                        t.before.integrated_lufs,
                        t.after.integrated_lufs,
                        t.after.true_peak_dbtp,
                        if t.pass { "PASS" } else { "FAIL" }
                    );
                }
                println!(
                    "max deviation {:.2} LU (tol {:.1}) -> {}",
                    rep.max_deviation_lu,
                    rep.tolerance_lu,
                    if rep.pass { "PASS" } else { "FAIL" }
                );
                if !dry_run {
                    println!("output: {}", out.display());
                }
            }
            if !rep.pass {
                std::process::exit(2);
            }
        }
        Cmd::Analyze { path, json } => {
            let files = if path.is_dir() {
                masterq_core::pipeline::list_tracks(&path)?
            } else {
                vec![path]
            };
            let mut rows = Vec::new();
            for f in files {
                let a = audio::read(&f)?;
                rows.push((
                    f.file_name().unwrap().to_string_lossy().to_string(),
                    a.duration_secs(),
                    a.sample_rate,
                    measure(&a)?,
                ));
            }
            if json {
                let v: Vec<_> = rows.iter().map(|(n, d, sr, m)| serde_json::json!({"file": n, "duration_secs": d, "sample_rate": sr, "loudness": m})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for (n, d, sr, m) in rows {
                    println!(
                        "{:<40} {:>6.1}s {}Hz  {:>6.1} LUFS  LRA {:>4.1}  TP {:>6.2} dBTP",
                        n, d, sr, m.integrated_lufs, m.lra, m.true_peak_dbtp
                    );
                }
            }
        }
        Cmd::Recommend {
            path,
            goal,
            save,
            json,
        } => {
            let goal = Goal::parse(&goal)
                .with_context(|| format!("unknown goal '{goal}' (streaming|balanced|loud)"))?;
            let files = if path.is_dir() {
                masterq_core::pipeline::list_tracks(&path)?
            } else {
                vec![path.clone()]
            };
            if files.is_empty() {
                bail!("no audio files found");
            }
            let mut analyses = Vec::new();
            for f in &files {
                let a = audio::read(f)?;
                analyses.push(analyze(&a, &f.file_name().unwrap().to_string_lossy())?);
            }
            let rec = if analyses.len() == 1 {
                recommend(&analyses[0], goal)
            } else {
                recommend_album(&analyses, goal)
            };
            if let Some(out) = &save {
                if let Some(d) = out.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(out, rec.preset.to_yaml())?;
            }
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"analysis": analyses, "recommendation": rec, "saved_preset": save})
                    )?
                );
            } else {
                for a in &analyses {
                    println!("{}: {:.1} LUFS, LRA {:.1}, TP {:.2} dBTP, PLR {:.1} dB, brightness {:.1} dB", a.file, a.loudness.integrated_lufs, a.loudness.lra, a.loudness.true_peak_dbtp, a.plr_db, a.brightness_db);
                }
                let p = &rec.preset;
                println!("\nRecommended ({}): target {:.1} LUFS · TP {:.1} dBTP · HPF {:.0} Hz · bass-mono <{:.0} Hz · comp {:.1}:1 @ {:.0} dB · tilt {:+.1} dB", if analyses.len() == 1 { "track" } else { "album" }, p.target_lufs, p.true_peak_dbtp, p.highpass_hz, p.mono_below_hz, p.comp_ratio, p.comp_threshold_db, p.tilt_db);
                println!("\nWhy:");
                for r in &rec.reasons {
                    println!("  - {r}");
                }
                if !rec.warnings.is_empty() {
                    println!("\nWarnings:");
                    for w in &rec.warnings {
                        println!("  ! {w}");
                    }
                }
                if let Some(s) = &save {
                    println!(
                        "\nsaved preset: {}  (masterq album|track --preset {})",
                        s.display(),
                        s.display()
                    );
                }
            }
        }
        Cmd::Preset { sub } => match sub {
            PresetCmd::List => {
                for n in Preset::builtin_names() {
                    println!("{n}");
                }
            }
            PresetCmd::Show { name } => {
                let p = Preset::builtin(&name).with_context(|| format!("unknown preset {name}"))?;
                print!("{}", p.to_yaml());
            }
            PresetCmd::Validate { file } => {
                Preset::load(&file)?;
                println!("OK");
            }
            PresetCmd::Init => print!("{}", Preset::default().to_yaml()),
        },
    }
    Ok(())
}
