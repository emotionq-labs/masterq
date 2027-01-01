//! Track and album mastering pipelines.
use crate::audio::{self, Audio, BitDepth};
use crate::dsp;
use crate::encode::{self, EncodeOptions, OutputFormat};
use crate::error::{Error, Result};
use crate::measure::{measure, Loudness};
use crate::preset::Preset;
use crate::resample::resample;
use crate::tags::{MetadataReport, SourceTags};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize)]
pub struct TrackReport {
    pub file: String,
    pub before: Loudness,
    pub after: Loudness,
    pub target_lufs: f64,
    pub true_peak_ceiling_dbtp: f64,
    /// Total static gain applied: the loudness search gain plus any final safety trim. Does not
    /// include the limiter's own gain reduction.
    pub gain_applied_db: f64,
    /// Original sample rate when the track was resampled before mastering.
    pub resampled_from_hz: Option<u32>,
    /// Metadata copied from an MP3 source; `None` if there was none or nothing was written.
    pub metadata: Option<MetadataReport>,
    /// Peaks of the mastered audio for drawing ([`Audio::waveform`]); not part of the JSON report.
    #[serde(skip)]
    pub waveform: Vec<f32>,
    pub pass: bool,
}

/// Resample `a` to `target` (if set and different) before mastering. Returns the original rate
/// when a conversion happened.
pub fn to_rate(a: Audio, target: Option<u32>) -> Result<(Audio, Option<u32>)> {
    match target {
        Some(t) if t != a.sample_rate => {
            let from = a.sample_rate;
            Ok((resample(&a, t)?, Some(from)))
        }
        _ => Ok((a, None)),
    }
}

/// Extra attenuation used when pulling a true-peak overshoot back under the ceiling.
const TP_PAD_DB: f64 = 0.01;

/// Loudness error left after a candidate has been trimmed under the ceiling.
fn error_after_trim(m: &Loudness, target: f64, ceiling: f64) -> f64 {
    let over = m.true_peak_dbtp - ceiling;
    let trim = if over > 0.0 { over + TP_PAD_DB } else { 0.0 };
    (target - (m.integrated_lufs - trim)).abs()
}

/// Search the input gain and limiter ceiling that land on `target` LUFS under `ceiling`
/// dBTP, and return the best pass. `render(gain_db, limiter_ceiling_db)` produces one.
///
/// Gain only follows the loudness error. If the meter still reads above the ceiling, the
/// limiter ceiling is lowered by that overshoot, so no headroom is reserved up front.
fn search<T>(
    mut gain: f64,
    target: f64,
    ceiling: f64,
    mut render: impl FnMut(f64, f64) -> Result<(T, Loudness)>,
) -> Result<(T, Loudness, f64)> {
    let mut limiter_ceiling = ceiling;
    let mut best: Option<(f64, T, Loudness, f64)> = None;
    for _ in 0..8 {
        let (out, m) = render(gain, limiter_ceiling)?;
        let err = target - m.integrated_lufs;
        let tp_over = m.true_peak_dbtp - ceiling;
        let score = error_after_trim(&m, target, ceiling);
        if best.as_ref().is_none_or(|b| score < b.0) {
            best = Some((score, out, m, gain));
        }
        if tp_over <= 0.0 && err.abs() <= 0.1 {
            break;
        }
        gain += err.clamp(-6.0, 6.0);
        if tp_over > 0.0 {
            limiter_ceiling -= tp_over + TP_PAD_DB;
        }
    }
    let (_, out, m, gain) = best.expect("at least one pass");
    Ok((out, m, gain))
}

/// If `m` is still above `ceiling`, attenuate `out` just enough to land under it. Returns the
/// updated measurement and the gain, which includes the trim.
fn trim_under_ceiling(
    out: &mut Audio,
    m: Loudness,
    gain: f64,
    ceiling: f64,
) -> Result<(Loudness, f64)> {
    if m.true_peak_dbtp <= ceiling {
        return Ok((m, gain));
    }
    let trim = ceiling - m.true_peak_dbtp - TP_PAD_DB;
    out.apply_gain_db(trim);
    Ok((measure(out)?, gain + trim))
}

pub fn master(audio: &Audio, p: &Preset) -> Result<(Audio, Loudness, f64)> {
    p.validate()?;
    let fs = audio.sample_rate as f64;
    let before = measure(audio)?;
    let mut base = audio.clone();
    dsp::highpass(&mut base.channels, fs, p.highpass_hz);
    dsp::tilt(&mut base.channels, fs, p.tilt_db);
    dsp::bass_mono(&mut base.channels, fs, p.mono_below_hz);
    dsp::compress(
        &mut base.channels,
        fs,
        p.comp_threshold_db,
        p.comp_ratio,
        p.comp_attack_ms,
        p.comp_release_ms,
    );
    let pre = measure(&base)?;
    if pre.integrated_lufs <= -150.0 {
        return Err(Error::Other(
            "input is silent; cannot reach target loudness".into(),
        ));
    }
    let (mut out, m, gain) = search(
        p.target_lufs - pre.integrated_lufs,
        p.target_lufs,
        p.true_peak_dbtp,
        |gain, limiter_ceiling| {
            let mut a = base.clone();
            a.apply_gain_db(gain);
            dsp::limit(
                &mut a.channels,
                fs,
                limiter_ceiling,
                p.limiter_lookahead_ms,
                p.limiter_release_ms,
            );
            let m = measure(&a)?;
            Ok((a, m))
        },
    )?;
    // Final safety trim if true peak is still above the ceiling.
    let (m, gain) = trim_under_ceiling(&mut out, m, gain, p.true_peak_dbtp)?;
    out.fade(p.fade_in_secs, p.fade_out_secs);
    let _ = before;
    Ok((out, m, gain))
}

/// Bars in a drawn waveform.
pub const WAVEFORM_BINS: usize = 200;

pub fn master_track(audio: &Audio, p: &Preset, name: &str) -> Result<(Audio, TrackReport)> {
    let before = measure(audio)?;
    let (out, after, gain) = master(audio, p)?;
    let pass = (after.integrated_lufs - p.target_lufs).abs() <= 0.5
        && after.true_peak_dbtp <= p.true_peak_dbtp + 0.05;
    let waveform = out.waveform(WAVEFORM_BINS);
    Ok((
        out,
        TrackReport {
            file: name.to_string(),
            before,
            after,
            target_lufs: p.target_lufs,
            true_peak_ceiling_dbtp: p.true_peak_dbtp,
            gain_applied_db: gain,
            resampled_from_hz: None,
            metadata: None,
            waveform,
            pass,
        },
    ))
}

#[derive(Clone, Debug, Serialize)]
pub struct AlbumReport {
    pub tracks: Vec<TrackReport>,
    pub max_deviation_lu: f64,
    pub tolerance_lu: f64,
    pub gap_secs: f64,
    /// Sample rate every track was converted to (None = tracks kept their own rates).
    pub sample_rate_hz: Option<u32>,
    pub concat_file: Option<String>,
    pub pass: bool,
}

pub const AUDIO_EXTS: &[&str] = &["wav", "mp3", "flac", "ogg", "m4a", "aac"];

/// List audio files in a directory sorted by file name (NN_ prefix ordering).
pub fn list_tracks(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
                && !p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('.'))
        })
        .collect();
    v.sort();
    // Same stem in several formats (e.g. 01_x.wav + 01_x.mp3): keep the best-quality one.
    let rank = |p: &Path| match p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("wav") => 0,
        Some("flac") => 1,
        Some("m4a") | Some("aac") => 2,
        Some("ogg") => 3,
        _ => 4,
    };
    let mut best: std::collections::BTreeMap<PathBuf, PathBuf> = std::collections::BTreeMap::new();
    for p in v {
        let key = p.with_extension("");
        match best.get(&key) {
            Some(cur) if rank(cur) <= rank(&p) => {}
            _ => {
                best.insert(key, p);
            }
        }
    }
    Ok(best.into_values().collect())
}

pub struct AlbumOptions {
    pub concat: bool,
    pub dry_run: bool,
}

pub fn master_album(
    input_dir: &Path,
    out_dir: &Path,
    p: &Preset,
    opts: &AlbumOptions,
    mut progress: impl FnMut(usize, usize, &str),
) -> Result<AlbumReport> {
    let files = list_tracks(input_dir)?;
    if files.is_empty() {
        return Err(Error::Other(format!(
            "no audio files in {}",
            input_dir.display()
        )));
    }
    let fmt = OutputFormat::parse(&p.output_format).unwrap_or(OutputFormat::Wav);
    let enc_opts = EncodeOptions {
        format: fmt,
        depth: BitDepth::parse(&p.bit_depth).unwrap_or(BitDepth::B24),
        dither: p.dither,
        mp3_kbps: p.mp3_kbps,
    };
    // Output rate: the preset's, else (concat only) the highest input rate if rates are mixed.
    let target_rate = if p.sample_rate != 0 {
        Some(p.sample_rate)
    } else if opts.concat {
        let rates = files
            .iter()
            .map(|f| audio::probe_sample_rate(f))
            .collect::<Result<Vec<_>>>()?;
        let max = rates.iter().copied().max().unwrap_or(0);
        rates.iter().any(|&r| r != max).then_some(max)
    } else {
        None
    };
    let mut reports = Vec::new();
    let mut concat: Option<Audio> = None;
    for (i, f) in files.iter().enumerate() {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        progress(i + 1, files.len(), &name);
        let (a, from) = to_rate(audio::read(f)?, target_rate)?;
        let (out, mut rep) = master_track(&a, p, &name)?;
        rep.resampled_from_hz = from;
        if !opts.dry_run {
            let stem = f.file_stem().unwrap().to_string_lossy();
            rep.metadata = encode::write_with_tags(
                &out_dir.join(format!("{stem}.{}", fmt.ext())),
                &out,
                &enc_opts,
                SourceTags::read_for(f, p)?.as_ref(),
            )?;
        }
        if opts.concat {
            match concat.as_mut() {
                None => concat = Some(out),
                Some(c)
                    if c.sample_rate == out.sample_rate
                        && c.channels.len() == out.channels.len() =>
                {
                    c.append_silence(p.gap_secs);
                    c.append(&out);
                }
                Some(_) => {
                    return Err(Error::Other(
                        "cannot concat tracks with different sample rate/channels".into(),
                    ))
                }
            }
        }
        reports.push(rep);
    }
    let lufs: Vec<f64> = reports.iter().map(|r| r.after.integrated_lufs).collect();
    let max_dev = lufs.iter().cloned().fold(f64::MIN, f64::max)
        - lufs.iter().cloned().fold(f64::MAX, f64::min);
    let mut concat_file = None;
    if let (Some(c), false) = (concat, opts.dry_run) {
        let path = out_dir.join(format!("00_album_continuous.{}", fmt.ext()));
        encode::write(&path, &c, &enc_opts)?;
        concat_file = Some(path.to_string_lossy().to_string());
    }
    let pass = reports.iter().all(|r| r.pass) && max_dev <= p.match_tolerance_lu;
    Ok(AlbumReport {
        tracks: reports,
        max_deviation_lu: max_dev,
        tolerance_lu: p.match_tolerance_lu,
        gap_secs: p.gap_secs,
        sample_rate_hz: target_rate,
        concat_file,
        pass,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudness(integrated_lufs: f64, true_peak_dbtp: f64) -> Loudness {
        Loudness {
            integrated_lufs,
            lra: 0.0,
            true_peak_dbtp,
            sample_peak_db: true_peak_dbtp,
        }
    }

    #[test]
    fn search_keeps_the_best_pass_not_the_last() {
        // The second pass comes closest to the target; later ones drift away again.
        let lufs = [-12.0, -10.2, -10.9, -11.0, -11.0, -11.0, -11.0, -11.0];
        let mut pass = 0;
        let (chosen, m, _) = search(0.0, -10.0, -1.0, |_, _| {
            pass += 1;
            Ok((pass, loudness(lufs[pass - 1], -1.5)))
        })
        .unwrap();
        assert_eq!((chosen, m.integrated_lufs), (2, -10.2));
    }

    #[test]
    fn search_fixes_overshoot_with_the_limiter_ceiling_not_the_gain() {
        // A meter that reads 0.4 dB above whatever ceiling the limiter was given.
        let (_, m, gain) = search(3.0, -10.0, -1.0, |gain, limiter_ceiling| {
            Ok(((), loudness(-13.0 + gain, limiter_ceiling + 0.4)))
        })
        .unwrap();
        assert_eq!(gain, 3.0);
        assert!(m.true_peak_dbtp <= -1.0, "{m:?}");
    }

    fn sine(amp: f32) -> Audio {
        let ch: Vec<f32> = (0..48_000)
            .map(|i| amp * (2.0 * std::f32::consts::PI * 997.0 * i as f32 / 48_000.0).sin())
            .collect();
        Audio::new(48_000, vec![ch.clone(), ch])
    }

    #[test]
    fn safety_trim_is_counted_in_the_reported_gain() {
        let mut a = sine(1.0);
        let m = measure(&a).unwrap();
        assert!(m.true_peak_dbtp > -0.5, "{m:?}");
        let (m2, gain) = trim_under_ceiling(&mut a, m, 2.5, -1.0).unwrap();
        assert!(m2.true_peak_dbtp <= -1.0, "{m2:?}");
        let trim = gain - 2.5;
        assert!(trim < -0.9, "trim {trim}");
        // The reported gain change matches what the meter saw.
        assert!((m2.true_peak_dbtp - (m.true_peak_dbtp + trim)).abs() < 0.02);
    }

    #[test]
    fn safety_trim_leaves_audio_under_the_ceiling_alone() {
        let mut a = sine(0.5);
        let before = a.channels.clone();
        let m = measure(&a).unwrap();
        let (_, gain) = trim_under_ceiling(&mut a, m, 2.5, -1.0).unwrap();
        assert_eq!(gain, 2.5);
        assert_eq!(a.channels, before);
    }
}
