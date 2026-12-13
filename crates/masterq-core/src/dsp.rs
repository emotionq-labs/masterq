//! DSP building blocks: biquad filters, bass-mono, compressor, lookahead limiter.
use std::f64::consts::PI;

#[derive(Clone, Copy, Default)]
pub struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn from(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }
    pub fn highpass(fs: f64, f0: f64, q: f64) -> Self {
        let w = 2.0 * PI * f0 / fs;
        let (s, c) = (w.sin(), w.cos());
        let a = s / (2.0 * q);
        Self::from(
            (1.0 + c) / 2.0,
            -(1.0 + c),
            (1.0 + c) / 2.0,
            1.0 + a,
            -2.0 * c,
            1.0 - a,
        )
    }
    pub fn lowpass(fs: f64, f0: f64, q: f64) -> Self {
        let w = 2.0 * PI * f0 / fs;
        let (s, c) = (w.sin(), w.cos());
        let a = s / (2.0 * q);
        Self::from(
            (1.0 - c) / 2.0,
            1.0 - c,
            (1.0 - c) / 2.0,
            1.0 + a,
            -2.0 * c,
            1.0 - a,
        )
    }
    pub fn low_shelf(fs: f64, f0: f64, gain_db: f64) -> Self {
        Self::shelf(fs, f0, gain_db, false)
    }
    pub fn high_shelf(fs: f64, f0: f64, gain_db: f64) -> Self {
        Self::shelf(fs, f0, gain_db, true)
    }
    fn shelf(fs: f64, f0: f64, gain_db: f64, high: bool) -> Self {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * PI * f0 / fs;
        let (s, c) = (w.sin(), w.cos());
        let alpha = s / 2.0 * 2f64.sqrt(); // S = 1
        let tsa = 2.0 * a.sqrt() * alpha;
        if high {
            Self::from(
                a * ((a + 1.0) + (a - 1.0) * c + tsa),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - tsa),
                (a + 1.0) - (a - 1.0) * c + tsa,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - tsa,
            )
        } else {
            Self::from(
                a * ((a + 1.0) - (a - 1.0) * c + tsa),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - tsa),
                (a + 1.0) + (a - 1.0) * c + tsa,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - tsa,
            )
        }
    }
    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// 4th-order (cascaded Butterworth) filter helper.
pub fn butter4_hp(fs: f64, f0: f64) -> [Biquad; 2] {
    [
        Biquad::highpass(fs, f0, 0.5412),
        Biquad::highpass(fs, f0, 1.3066),
    ]
}
pub fn butter4_lp(fs: f64, f0: f64) -> [Biquad; 2] {
    [
        Biquad::lowpass(fs, f0, 0.5412),
        Biquad::lowpass(fs, f0, 1.3066),
    ]
}

pub fn highpass(channels: &mut [Vec<f32>], fs: f64, f0: f64) {
    if f0 <= 0.0 {
        return;
    }
    for ch in channels {
        let mut f = butter4_hp(fs, f0);
        for s in ch.iter_mut() {
            let t = f[0].process(*s as f64);
            *s = f[1].process(t) as f32;
        }
    }
}

pub fn tilt(channels: &mut [Vec<f32>], fs: f64, db: f64) {
    if db == 0.0 {
        return;
    }
    for ch in channels {
        let mut lo = Biquad::low_shelf(fs, 250.0, -db / 2.0);
        let mut hi = Biquad::high_shelf(fs, 4000.0, db / 2.0);
        for s in ch.iter_mut() {
            let t = lo.process(*s as f64);
            *s = hi.process(t) as f32;
        }
    }
}

/// Make content below `f0` mono (stereo only).
///
/// Works in mid/side: the mid signal is left untouched and the side signal goes
/// through a 4th-order Butterworth high-pass at `f0`, so stereo width below `f0`
/// is removed (-3 dB at `f0`, -24 dB/oct below it) while mono bass keeps its level
/// and phase. (A "complementary" split, `x - lowpass(x)`, is not a high-pass for
/// a non-linear-phase low-pass: it boosts the side signal around `f0`.)
pub fn bass_mono(channels: &mut [Vec<f32>], fs: f64, f0: f64) {
    if f0 <= 0.0 || channels.len() != 2 {
        return;
    }
    let n = channels[0].len();
    let mut hp = butter4_hp(fs, f0);
    for i in 0..n {
        let l = channels[0][i] as f64;
        let r = channels[1][i] as f64;
        let mid = (l + r) * 0.5;
        let side = (l - r) * 0.5;
        let side = hp[0].process(side);
        let side = hp[1].process(side);
        channels[0][i] = (mid + side) as f32;
        channels[1][i] = (mid - side) as f32;
    }
}

/// Stereo-linked feed-forward peak compressor with soft knee-free ratio.
pub fn compress(
    channels: &mut [Vec<f32>],
    fs: f64,
    thr_db: f64,
    ratio: f64,
    atk_ms: f64,
    rel_ms: f64,
) {
    if ratio <= 1.0 || channels.is_empty() {
        return;
    }
    let n = channels[0].len();
    let a_a = (-1.0 / (atk_ms.max(0.1) * 0.001 * fs)).exp();
    let a_r = (-1.0 / (rel_ms.max(1.0) * 0.001 * fs)).exp();
    let mut env_db = -120.0f64;
    for i in 0..n {
        let peak = channels
            .iter()
            .map(|c| c[i].abs() as f64)
            .fold(0.0, f64::max);
        let lvl = if peak > 1e-6 {
            20.0 * peak.log10()
        } else {
            -120.0
        };
        let coef = if lvl > env_db { a_a } else { a_r };
        env_db = coef * env_db + (1.0 - coef) * lvl;
        let over = env_db - thr_db;
        let gr_db = if over > 0.0 {
            -over * (1.0 - 1.0 / ratio)
        } else {
            0.0
        };
        let g = 10f64.powf(gr_db / 20.0) as f32;
        for c in channels.iter_mut() {
            c[i] *= g;
        }
    }
}

/// Half-width in samples of the true-peak interpolation kernels.
const TP_HALF: usize = 12;

/// Fractional-delay kernels at 1/4, 1/2 and 3/4 of a sample for 4x true-peak
/// detection: Hann-windowed sinc, normalized to unity gain at DC.
fn true_peak_kernels() -> [[f64; 2 * TP_HALF]; 3] {
    let mut kernels = [[0.0; 2 * TP_HALF]; 3];
    for (phase, kernel) in kernels.iter_mut().enumerate() {
        let t = (phase + 1) as f64 / 4.0;
        for (m, w) in kernel.iter_mut().enumerate() {
            // Distance from the interpolated point to tap `m`; never zero.
            let x = m as f64 - (TP_HALF - 1) as f64 - t;
            let sinc = (PI * x).sin() / (PI * x);
            let window = 0.5 + 0.5 * (PI * x / TP_HALF as f64).cos();
            *w = sinc * window;
        }
        let sum: f64 = kernel.iter().sum();
        kernel.iter_mut().for_each(|w| *w /= sum);
    }
    kernels
}

/// Peak magnitude at each sample across all channels, including the band-limited
/// waveform between samples. Both ends of an interval receive its inter-sample peak.
fn true_peak_envelope(channels: &[Vec<f32>]) -> Vec<f64> {
    let n = channels[0].len();
    let kernels = true_peak_kernels();
    let mut peak = vec![0.0f64; n];
    for c in channels {
        // Zero-padded copy so that `padded[i..i + 2 * TP_HALF]` covers samples
        // `i - TP_HALF + 1 ..= i + TP_HALF`.
        let mut padded = vec![0.0f64; n + 2 * TP_HALF - 1];
        for (d, &s) in padded[TP_HALF - 1..].iter_mut().zip(c) {
            *d = s as f64;
        }
        for i in 0..n {
            let window = &padded[i..i + 2 * TP_HALF];
            let mut between = 0.0f64;
            for kernel in &kernels {
                let y: f64 = kernel.iter().zip(window).map(|(w, s)| w * s).sum();
                between = between.max(y.abs());
            }
            peak[i] = peak[i].max(between).max((c[i] as f64).abs());
            if i + 1 < n {
                peak[i + 1] = peak[i + 1].max(between);
            }
        }
    }
    peak
}

/// Lookahead true-peak limiter. Detection reconstructs the waveform at 4x with a
/// windowed-sinc interpolator; the pipeline verifies the final true peak with a
/// proper meter and trims if needed.
pub fn limit(
    channels: &mut [Vec<f32>],
    fs: f64,
    ceiling_db: f64,
    lookahead_ms: f64,
    release_ms: f64,
) {
    if channels.is_empty() {
        return;
    }
    let n = channels[0].len();
    let ceil = 10f64.powf(ceiling_db / 20.0);
    let la = ((lookahead_ms * 0.001 * fs) as usize).max(1);
    // Required gain per sample.
    let need: Vec<f64> = true_peak_envelope(channels)
        .into_iter()
        .map(|p| if p > ceil { ceil / p } else { 1.0 })
        .collect();
    // Sliding-window minimum over [i-la, i] equivalent: gain at i = min(need[i..i+la]).
    let mut min_g = vec![1.0f64; n];
    let mut dq: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    for j in (0..n).rev() {
        while let Some(&b) = dq.back() {
            if need[b] >= need[j] {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(j);
        while let Some(&f) = dq.front() {
            if f >= j + la {
                dq.pop_front();
            } else {
                break;
            }
        }
        min_g[j] = need[*dq.front().unwrap()];
    }
    // Instant attack here (averaged into a ramp below), exponential release.
    let rel = (-1.0 / (release_ms.max(1.0) * 0.001 * fs)).exp();
    let mut smooth = vec![1.0f64; n];
    let mut g = 1.0f64;
    for j in 0..n {
        let target = min_g[j];
        g = if target < g {
            target
        } else {
            rel * g + (1.0 - rel) * target
        };
        smooth[j] = g.min(1.0);
    }
    // Averaging the last `la` values turns each attack into a ramp. `min_g` already
    // looks `la` samples ahead, so the ramp is complete when the peak arrives
    // (avg[j] <= need[j]) and the audio does not have to be delayed.
    let mut acc = 0.0f64;
    let mut avg = vec![1.0f64; n];
    for j in 0..n {
        acc += smooth[j];
        if j >= la {
            acc -= smooth[j - la];
        }
        let cnt = (j + 1).min(la) as f64;
        avg[j] = acc / cnt;
    }
    for c in channels.iter_mut() {
        for (x, g) in c.iter_mut().zip(&avg) {
            *x = (*x as f64 * g.min(1.0)) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;
    use crate::measure::measure;

    /// A sine at fs/4 sampled 45 degrees off its crests: samples reach only -3 dBFS
    /// while the reconstructed waveform reaches 0 dBTP.
    fn inter_sample_sine(fs: u32, secs: f64) -> Audio {
        let n = (fs as f64 * secs) as usize;
        let s: Vec<f32> = (0..n)
            .map(|i| {
                (std::f64::consts::FRAC_PI_2 * i as f64 + std::f64::consts::FRAC_PI_4).sin() as f32
            })
            .collect();
        Audio::new(fs, vec![s.clone(), s])
    }

    #[test]
    fn limiter_catches_inter_sample_peaks() {
        let mut a = inter_sample_sine(48000, 2.0);
        let before = measure(&a).unwrap();
        assert!(before.sample_peak_db < -2.9, "{before:?}");
        assert!(before.true_peak_dbtp > -0.3, "{before:?}");
        limit(&mut a.channels, 48000.0, -1.0, 5.0, 80.0);
        // Skip the abrupt start and end of the test tone.
        let mid = Audio::new(
            48000,
            a.channels.iter().map(|c| c[4800..91200].to_vec()).collect(),
        );
        let after = measure(&mid).unwrap();
        // For this tone the true peak is exactly sample peak + 3.01 dB, so check
        // the -1 dBTP ceiling analytically ...
        let true_peak = after.sample_peak_db + 20.0 * std::f64::consts::SQRT_2.log10();
        assert!((true_peak + 1.0).abs() < 0.05, "{after:?}");
        // ... and with the meter, which reads about 0.1 dB high at fs/4.
        assert!(after.true_peak_dbtp <= -0.85, "{after:?}");
    }

    #[test]
    fn limiter_leaves_quiet_audio_untouched() {
        let ramp: Vec<f32> = (0..4800).map(|i| i as f32 / 48000.0).collect();
        let mut channels = vec![ramp.clone(), ramp.clone()];
        limit(&mut channels, 48000.0, -1.0, 5.0, 80.0);
        assert_eq!(channels, vec![ramp.clone(), ramp]);
    }

    #[test]
    fn limiter_does_not_shift_audio() {
        // One over-the-ceiling click in the middle and a marker on the last sample.
        let mut s = vec![0.0f32; 4800];
        s[2400] = 1.0;
        s[4799] = 0.25;
        let mut channels = vec![s];
        limit(&mut channels, 48000.0, -6.0, 5.0, 80.0);
        let out = &channels[0];
        let peak = (0..out.len())
            .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
            .unwrap();
        assert_eq!(peak, 2400);
        assert!(out[2400] <= 10f32.powf(-6.0 / 20.0) + 1e-6);
        assert!(out[4799] > 0.0, "last sample was dropped");
    }

    /// RMS of the steady part of `x` (skips the first second of filter settling).
    fn rms(x: &[f32], fs: f64) -> f64 {
        let x = &x[fs as usize..];
        (x.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
    }

    fn sine_pair(fs: f64, freq: f64, right_sign: f32) -> Vec<Vec<f32>> {
        let n = (fs * 3.0) as usize;
        let l: Vec<f32> = (0..n)
            .map(|i| (0.5 * (2.0 * std::f64::consts::PI * freq * i as f64 / fs).sin()) as f32)
            .collect();
        let r: Vec<f32> = l.iter().map(|s| s * right_sign).collect();
        vec![l, r]
    }

    fn side_rms(c: &[Vec<f32>], fs: f64) -> f64 {
        let s: Vec<f32> = c[0].iter().zip(&c[1]).map(|(l, r)| (l - r) * 0.5).collect();
        rms(&s, fs)
    }

    #[test]
    fn bass_mono_removes_side_content_below_the_cutoff() {
        let fs = 48000.0;
        for (freq, min_db) in [(30.0, 40.0), (60.0, 18.0), (80.0, 10.0)] {
            // Pure side content: left and right in antiphase.
            let mut c = sine_pair(fs, freq, -1.0);
            let before = side_rms(&c, fs);
            bass_mono(&mut c, fs, 120.0);
            let dropped = 20.0 * (before / side_rms(&c, fs)).log10();
            assert!(
                dropped >= min_db,
                "{freq} Hz side only dropped {dropped:.1} dB (want >= {min_db})"
            );
        }
    }

    #[test]
    fn bass_mono_keeps_mono_bass_and_wide_highs_intact() {
        let fs = 48000.0;
        // In-phase bass is mid only: must pass through unchanged.
        let mut mono = sine_pair(fs, 60.0, 1.0);
        let orig = mono.clone();
        bass_mono(&mut mono, fs, 120.0);
        assert_eq!(mono, orig);
        // Wide content well above the cutoff keeps its width (within 0.5 dB).
        let mut wide = sine_pair(fs, 2000.0, -1.0);
        let before = side_rms(&wide, fs);
        bass_mono(&mut wide, fs, 120.0);
        let change = 20.0 * (side_rms(&wide, fs) / before).log10();
        assert!(change.abs() < 0.5, "2 kHz side changed by {change:.2} dB");
    }

    #[test]
    fn bass_mono_ignores_mono_and_disabled_input() {
        let mut one = vec![vec![0.5f32; 100]];
        bass_mono(&mut one, 48000.0, 120.0);
        assert_eq!(one, vec![vec![0.5f32; 100]]);
        let mut c = sine_pair(48000.0, 60.0, -1.0);
        let orig = c.clone();
        bass_mono(&mut c, 48000.0, 0.0);
        assert_eq!(c, orig);
    }
}
