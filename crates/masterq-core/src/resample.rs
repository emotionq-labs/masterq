//! Sample-rate conversion (FFT-based, high quality, offline).
use crate::audio::Audio;
use crate::error::{Error, Result};
use audioadapter::Adapter;
use audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{Fft, FixedSync, Resampler, WindowFunction};

/// Resample `audio` to `target_rate` Hz. Returns a clone when the rate already matches.
///
/// Resampling can overshoot the input peak; mastering always runs the true-peak limiter
/// afterwards, so resample *before* the DSP chain, never after it.
pub fn resample(audio: &Audio, target_rate: u32) -> Result<Audio> {
    if audio.sample_rate == target_rate {
        return Ok(audio.clone());
    }
    let frames = audio.frames();
    let nch = audio.channels.len();
    if frames == 0 || nch == 0 {
        return Ok(Audio::new(target_rate, audio.channels.clone()));
    }
    let err = |e: &dyn std::fmt::Display| Error::Other(format!("resample error: {e}"));
    let mut rs = Fft::<f32>::new_custom(
        audio.sample_rate as usize,
        target_rate as usize,
        1024,
        1,
        nch,
        WindowFunction::BlackmanHarris2,
        FixedSync::Both,
    )
    .map_err(|e| err(&e))?;
    let input =
        SequentialSliceOfVecs::new(audio.channels.as_slice(), nch, frames).map_err(|e| err(&e))?;
    let out = rs.process_all(&input, frames, None).map_err(|e| err(&e))?;
    let n = out.frames();
    let channels = (0..nch)
        .map(|c| {
            (0..n)
                .map(|i| out.read_sample(c, i).unwrap_or(0.0))
                .collect()
        })
        .collect();
    Ok(Audio::new(target_rate, channels))
}
