//! EBU R128 loudness / true-peak measurement.
use crate::audio::Audio;
use crate::error::{Error, Result};
use ebur128::{EbuR128, Mode};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Loudness {
    pub integrated_lufs: f64,
    pub lra: f64,
    pub true_peak_dbtp: f64,
    pub sample_peak_db: f64,
}

fn lin_to_db(x: f64) -> f64 {
    if x <= 0.0 {
        -200.0
    } else {
        20.0 * x.log10()
    }
}

pub fn measure(audio: &Audio) -> Result<Loudness> {
    measure_with_progress(audio, |_| {})
}

/// Like [`measure`], calling `progress` with the measured share of the audio (0 to 1).
pub fn measure_with_progress(audio: &Audio, mut progress: impl FnMut(f64)) -> Result<Loudness> {
    let ch = audio.channels.len() as u32;
    let mut m = EbuR128::new(
        ch,
        audio.sample_rate,
        Mode::I | Mode::LRA | Mode::TRUE_PEAK | Mode::SAMPLE_PEAK,
    )
    .map_err(|e| Error::Measure(e.to_string()))?;
    // One second at a time. The meter keeps its state between calls, so the result is the same.
    let frames = audio.frames();
    let step = (audio.sample_rate as usize).max(1);
    for start in (0..frames).step_by(step) {
        let end = (start + step).min(frames);
        let planar: Vec<&[f32]> = audio.channels.iter().map(|c| &c[start..end]).collect();
        m.add_frames_planar_f32(&planar)
            .map_err(|e| Error::Measure(e.to_string()))?;
        progress(end as f64 / frames as f64);
    }
    let integrated = m
        .loudness_global()
        .map_err(|e| Error::Measure(e.to_string()))?;
    let lra = m
        .loudness_range()
        .map_err(|e| Error::Measure(e.to_string()))?;
    let mut tp = 0f64;
    let mut sp = 0f64;
    for c in 0..ch {
        tp = tp.max(m.true_peak(c).map_err(|e| Error::Measure(e.to_string()))?);
        sp = sp.max(
            m.sample_peak(c)
                .map_err(|e| Error::Measure(e.to_string()))?,
        );
    }
    Ok(Loudness {
        integrated_lufs: if integrated.is_finite() {
            integrated
        } else {
            -200.0
        },
        lra,
        true_peak_dbtp: lin_to_db(tp),
        sample_peak_db: lin_to_db(sp),
    })
}
