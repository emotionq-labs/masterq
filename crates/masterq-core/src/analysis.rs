//! Track analysis and heuristic mastering-parameter recommendation.
//!
//! The recommendation is rule-based (not a trained model) and every decision
//! carries a human-readable reason so humans and AI agents can review it.
use crate::audio::Audio;
use crate::dsp;
use crate::error::Result;
use crate::measure::{measure_with_progress, Loudness};
use crate::note::{as_text, Note, NoteKind};
use crate::preset::Preset;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// -14 LUFS: platform loudness-normalization friendly.
    Streaming,
    /// -12 LUFS.
    Balanced,
    /// -10 LUFS.
    Loud,
}

impl Goal {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "streaming" => Some(Self::Streaming),
            "balanced" => Some(Self::Balanced),
            "loud" => Some(Self::Loud),
            _ => None,
        }
    }
    pub fn lufs(self) -> f64 {
        match self {
            Self::Streaming => -14.0,
            Self::Balanced => -12.0,
            Self::Loud => -10.0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Analysis {
    pub file: String,
    pub duration_secs: f64,
    pub sample_rate: u32,
    pub channels: usize,
    pub loudness: Loudness,
    /// True peak minus integrated loudness (dB): headroom/dynamics indicator.
    pub plr_db: f64,
    /// Band energies in dB relative to total energy.
    pub sub_db: f64,
    pub low_db: f64,
    pub mid_db: f64,
    pub high_db: f64,
    /// 10*log10(high/mid): brightness indicator.
    pub brightness_db: f64,
    /// Side/total energy of content below 120 Hz (dB). -200 if mono/not stereo.
    pub low_side_db: f64,
    /// L/R correlation (-1..1), None for mono files.
    pub correlation: Option<f64>,
    pub dc_offset: f64,
    pub clipped_samples: usize,
    pub leading_silence_secs: f64,
    pub trailing_silence_secs: f64,
}

fn db(x: f64) -> f64 {
    if x <= 1e-20 {
        -200.0
    } else {
        10.0 * x.log10()
    }
}

fn energy(x: &[f32]) -> f64 {
    x.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>()
}

fn lowpassed(x: &[f32], fs: f64, f0: f64) -> Vec<f32> {
    let mut f = dsp::butter4_lp(fs, f0);
    x.iter()
        .map(|&s| {
            let t = f[0].process(s as f64);
            f[1].process(t) as f32
        })
        .collect()
}

pub fn analyze(audio: &Audio, name: &str) -> Result<Analysis> {
    analyze_with_progress(audio, name, |_| {})
}

/// Share of the analysis time that loudness measurement takes; the band filters take the rest.
const MEASURE_SHARE: f64 = 0.45;

/// Like [`analyze`], calling `progress` with the finished share of the work (0 to 1).
pub fn analyze_with_progress(
    audio: &Audio,
    name: &str,
    mut progress: impl FnMut(f64),
) -> Result<Analysis> {
    let fs = audio.sample_rate as f64;
    let n = audio.frames();
    let loud = measure_with_progress(audio, |p| progress(p * MEASURE_SHARE))?;
    // Mono mix for spectral bands.
    let nch = audio.channels.len();
    let mono: Vec<f32> = (0..n)
        .map(|i| audio.channels.iter().map(|c| c[i]).sum::<f32>() / nch as f32)
        .collect();
    // Three filters on the mono mix, and one per channel for stereo.
    let filters = if nch == 2 { 5.0 } else { 3.0 };
    let mut filtered = 0.0;
    let mut lowpass = |x: &[f32], f0: f64| {
        let y = lowpassed(x, fs, f0);
        filtered += 1.0;
        progress(MEASURE_SHARE + (1.0 - MEASURE_SHARE) * filtered / filters);
        y
    };
    let lp30 = lowpass(&mono, 30.0);
    let lp120 = lowpass(&mono, 120.0);
    let lp4k = lowpass(&mono, 4000.0);
    let e_total = energy(&mono).max(1e-20);
    let e_sub = energy(&lp30);
    let e_low = (0..n)
        .map(|i| ((lp120[i] - lp30[i]) as f64).powi(2))
        .sum::<f64>();
    let e_mid = (0..n)
        .map(|i| ((lp4k[i] - lp120[i]) as f64).powi(2))
        .sum::<f64>();
    let e_high = (0..n)
        .map(|i| ((mono[i] - lp4k[i]) as f64).powi(2))
        .sum::<f64>();

    let (low_side_db, correlation) = if nch == 2 {
        let l = &audio.channels[0];
        let r = &audio.channels[1];
        let ll = lowpass(l, 120.0);
        let lr = lowpass(r, 120.0);
        let side: f64 = (0..n)
            .map(|i| (((ll[i] - lr[i]) * 0.5) as f64).powi(2))
            .sum();
        let tot: f64 = (0..n)
            .map(|i| {
                (((ll[i] + lr[i]) * 0.5) as f64).powi(2) + (((ll[i] - lr[i]) * 0.5) as f64).powi(2)
            })
            .sum();
        let (mut sl, mut sr, mut slr) = (0f64, 0f64, 0f64);
        for i in 0..n {
            let (a, b) = (l[i] as f64, r[i] as f64);
            sl += a * a;
            sr += b * b;
            slr += a * b;
        }
        let corr = if sl > 0.0 && sr > 0.0 {
            slr / (sl * sr).sqrt()
        } else {
            1.0
        };
        (db(side / tot.max(1e-20)), Some(corr))
    } else {
        (-200.0, None)
    };

    let dc = audio
        .channels
        .iter()
        .map(|c| c.iter().map(|&s| s as f64).sum::<f64>() / n.max(1) as f64)
        .fold(0.0, |a: f64, b| a.max(b.abs()));
    let clipped = audio
        .channels
        .iter()
        .map(|c| {
            let mut run = 0usize;
            let mut cnt = 0usize;
            for &s in c {
                if s.abs() >= 0.999 {
                    run += 1;
                    if run == 3 {
                        cnt += 1;
                    }
                } else {
                    run = 0;
                }
            }
            cnt
        })
        .sum();
    let thr = 10f32.powf(-60.0 / 20.0);
    let loud_at = |i: usize| audio.channels.iter().any(|c| c[i].abs() > thr);
    let first = (0..n).find(|&i| loud_at(i)).unwrap_or(n);
    let last = (0..n)
        .rev()
        .find(|&i| loud_at(i))
        .map(|i| i + 1)
        .unwrap_or(0);

    Ok(Analysis {
        file: name.to_string(),
        duration_secs: audio.duration_secs(),
        sample_rate: audio.sample_rate,
        channels: nch,
        plr_db: loud.true_peak_dbtp - loud.integrated_lufs,
        loudness: loud,
        sub_db: db(e_sub / e_total),
        low_db: db(e_low / e_total),
        mid_db: db(e_mid / e_total),
        high_db: db(e_high / e_total),
        brightness_db: db(e_high) - db(e_mid),
        low_side_db,
        correlation,
        dc_offset: dc,
        clipped_samples: clipped,
        leading_silence_secs: first as f64 / fs,
        trailing_silence_secs: (n - last) as f64 / fs,
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct Recommendation {
    pub preset: Preset,
    /// One line per decision explaining why.
    #[serde(serialize_with = "as_text")]
    pub reasons: Vec<Note>,
    #[serde(serialize_with = "as_text")]
    pub warnings: Vec<Note>,
}

/// Max limiter gain reduction (dB) we accept before lowering the target.
const MAX_LIMITER_REDUCTION_DB: f64 = 5.0;

pub fn recommend(a: &Analysis, goal: Goal) -> Recommendation {
    let mut p = Preset {
        name: "recommended".into(),
        ..Preset::default()
    };
    let mut why = Vec::new();
    let mut warn = Vec::new();
    p.true_peak_dbtp = -1.0;

    // Target loudness: goal, capped by how much limiting the material can take.
    let mut target = goal.lufs();
    let needed_reduction =
        (a.loudness.true_peak_dbtp + (target - a.loudness.integrated_lufs)) - p.true_peak_dbtp;
    if needed_reduction > MAX_LIMITER_REDUCTION_DB {
        let cap = p.true_peak_dbtp - a.plr_db + MAX_LIMITER_REDUCTION_DB;
        let capped = cap.max(-16.0).min(target);
        if capped < target {
            why.push(Note::new(
                NoteKind::TargetCapped,
                &[
                    (target, 1),
                    (capped, 1),
                    (needed_reduction, 1),
                    (a.plr_db, 1),
                    (MAX_LIMITER_REDUCTION_DB, 0),
                ],
            ));
            target = capped;
        }
    } else {
        why.push(Note::new(
            NoteKind::TargetForGoal,
            &[(target, 1), (needed_reduction.max(0.0), 1)],
        ));
    }
    p.target_lufs = (target * 10.0).round() / 10.0;
    why.push(Note::new(
        NoteKind::TruePeakCeiling,
        &[(p.true_peak_dbtp, 1)],
    ));

    // High-pass from sub-bass share.
    p.highpass_hz = if a.sub_db < -50.0 {
        0.0
    } else if a.sub_db > -25.0 {
        35.0
    } else if a.sub_db > -35.0 {
        30.0
    } else {
        25.0
    };
    why.push(if p.highpass_hz == 0.0 {
        Note::new(NoteKind::HighpassOff, &[(a.sub_db, 0)])
    } else {
        Note::new(NoteKind::Highpass, &[(p.highpass_hz, 0), (a.sub_db, 0)])
    });

    // Bass mono from low-band stereo width.
    if a.channels == 2 {
        p.mono_below_hz = if a.low_side_db > -12.0 {
            150.0
        } else if a.low_side_db > -30.0 {
            120.0
        } else {
            0.0
        };
        why.push(if p.mono_below_hz == 0.0 {
            Note::new(NoteKind::BassMonoOff, &[(a.low_side_db, 0)])
        } else {
            Note::new(
                NoteKind::BassMono,
                &[(p.mono_below_hz, 0), (a.low_side_db, 0)],
            )
        });
    } else {
        p.mono_below_hz = 0.0;
    }

    // Compression from dynamics.
    let lra = a.loudness.lra;
    if a.plr_db > 18.0 || lra > 12.0 {
        p.comp_ratio = 2.0;
        p.comp_threshold_db = (a.loudness.integrated_lufs + 3.0).round();
        why.push(Note::new(
            NoteKind::CompressorWide,
            &[(p.comp_threshold_db, 0), (a.plr_db, 1), (lra, 1)],
        ));
    } else if a.plr_db > 12.0 {
        p.comp_ratio = 1.5;
        p.comp_threshold_db = (a.loudness.integrated_lufs + 3.0).round();
        why.push(Note::new(
            NoteKind::CompressorModerate,
            &[(p.comp_threshold_db, 0), (a.plr_db, 1)],
        ));
    } else {
        p.comp_ratio = 1.0;
        why.push(Note::new(NoteKind::CompressorOff, &[(a.plr_db, 1)]));
    }

    // Tonal balance (heuristic thresholds).
    p.tilt_db = if a.brightness_db < -20.0 {
        1.0
    } else if a.brightness_db > -4.0 {
        -1.0
    } else {
        0.0
    };
    let tilt = match p.tilt_db {
        t if t > 0.0 => NoteKind::TiltDark,
        t if t < 0.0 => NoteKind::TiltBright,
        _ => NoteKind::TiltBalanced,
    };
    why.push(Note::new(tilt, &[(a.brightness_db, 1)]));

    // Warnings.
    if a.clipped_samples > 0 {
        warn.push(Note::new(
            NoteKind::Clipped,
            &[(a.clipped_samples as f64, 0)],
        ));
    }
    if a.dc_offset > 0.002 {
        warn.push(Note::new(NoteKind::DcOffset, &[(a.dc_offset, 4)]));
    }
    if let Some(c) = a.correlation {
        if c < 0.0 {
            warn.push(Note::new(NoteKind::OutOfPhase, &[(c, 2)]));
        } else if c < 0.3 {
            warn.push(Note::new(NoteKind::VeryWide, &[(c, 2)]));
        }
    }
    if a.loudness.integrated_lufs <= -150.0 {
        warn.push(Note::new(NoteKind::Unmeasurable, &[]));
    }
    if a.sample_rate < 44100 {
        warn.push(Note::new(
            NoteKind::LowSampleRate,
            &[(a.sample_rate as f64, 0)],
        ));
    }
    if a.leading_silence_secs > 1.0 {
        warn.push(Note::new(
            NoteKind::LeadingSilence,
            &[(a.leading_silence_secs, 1)],
        ));
    }
    if a.trailing_silence_secs > 3.0 {
        warn.push(Note::new(
            NoteKind::TrailingSilence,
            &[(a.trailing_silence_secs, 1)],
        ));
    }
    Recommendation {
        preset: p,
        reasons: why,
        warnings: warn,
    }
}

/// Album-level recommendation: one shared preset so all tracks match.
pub fn recommend_album(analyses: &[Analysis], goal: Goal) -> Recommendation {
    let recs: Vec<Recommendation> = analyses.iter().map(|a| recommend(a, goal)).collect();
    let mut base = recs[0].preset.clone();
    base.name = "recommended-album".into();
    // Shared target = the most conservative per-track target so every track can reach it.
    base.target_lufs = recs
        .iter()
        .map(|r| r.preset.target_lufs)
        .fold(f64::MAX, f64::min);
    base.highpass_hz = recs
        .iter()
        .map(|r| r.preset.highpass_hz)
        .fold(0.0, f64::max);
    base.mono_below_hz = recs
        .iter()
        .map(|r| r.preset.mono_below_hz)
        .fold(0.0, f64::max);
    base.comp_ratio = recs.iter().map(|r| r.preset.comp_ratio).fold(0.0, f64::max);
    base.tilt_db = 0.0;
    let mut why = vec![Note::new(
        NoteKind::AlbumTarget,
        &[(base.target_lufs, 1), (goal.lufs(), 0)],
    )];
    let lo = analyses
        .iter()
        .map(|a| a.loudness.integrated_lufs)
        .fold(f64::MAX, f64::min);
    let hi = analyses
        .iter()
        .map(|a| a.loudness.integrated_lufs)
        .fold(f64::MIN, f64::max);
    why.push(Note::new(
        NoteKind::AlbumSpread,
        &[(hi - lo, 1), (lo, 1), (hi, 1)],
    ));
    why.push(Note::new(NoteKind::AlbumShared, &[]));
    let mut warn = Vec::new();
    for (a, r) in analyses.iter().zip(&recs) {
        for w in &r.warnings {
            warn.push(Note {
                file: Some(a.file.clone()),
                ..w.clone()
            });
        }
    }
    Recommendation {
        preset: base,
        reasons: why,
        warnings: warn,
    }
}
