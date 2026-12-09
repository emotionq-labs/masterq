//! masterq-core: loudness measurement and mastering DSP for music releases.
pub mod analysis;
pub mod audio;
pub mod dsp;
pub mod error;
pub mod measure;
pub mod pipeline;
pub mod preset;

pub use analysis::{analyze, recommend, recommend_album, Analysis, Goal, Recommendation};
pub use audio::{Audio, BitDepth};
pub use error::{Error, Result};
pub use measure::{measure, Loudness};
pub use pipeline::{master_album, master_track, AlbumOptions, AlbumReport, TrackReport};
pub use preset::Preset;

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(fs: u32, secs: f64, amp: f32) -> Audio {
        let n = (fs as f64 * secs) as usize;
        let mk = |f: f64| -> Vec<f32> {
            (0..n)
                .map(|i| amp * (2.0 * std::f64::consts::PI * f * i as f64 / fs as f64).sin() as f32)
                .collect()
        };
        Audio::new(fs, vec![mk(220.0), mk(330.0)])
    }

    #[test]
    fn hits_target_and_ceiling() {
        let a = tone(44100, 12.0, 0.1);
        let p = Preset::default();
        let (_, rep) = master_track(&a, &p, "t").unwrap();
        assert!(
            (rep.after.integrated_lufs - p.target_lufs).abs() < 0.5,
            "{:?}",
            rep.after
        );
        assert!(
            rep.after.true_peak_dbtp <= p.true_peak_dbtp + 0.05,
            "{:?}",
            rep.after
        );
        assert!(rep.pass);
    }

    #[test]
    fn loud_preset_respects_ceiling() {
        let a = tone(48000, 10.0, 0.5);
        let p = Preset::builtin("loud").unwrap();
        let (_, rep) = master_track(&a, &p, "t").unwrap();
        assert!(
            rep.after.true_peak_dbtp <= p.true_peak_dbtp + 0.05,
            "{:?}",
            rep.after
        );
    }

    #[test]
    fn recommend_is_valid_and_reasoned() {
        let a = tone(44100, 10.0, 0.3);
        let an = analyze(&a, "t.wav").unwrap();
        let r = recommend(&an, Goal::Streaming);
        r.preset.validate().unwrap();
        assert!(!r.reasons.is_empty());
        assert!(r.preset.target_lufs <= -10.0 && r.preset.target_lufs >= -16.0);
    }

    #[test]
    fn dense_material_caps_target() {
        // Near-full-scale square-ish signal: very low PLR is fine, but a spiky one must be capped.
        let mut a = tone(44100, 10.0, 0.02);
        for i in (0..a.frames()).step_by(22050) {
            for c in &mut a.channels {
                c[i] = 0.95;
            }
        }
        let an = analyze(&a, "spiky.wav").unwrap();
        let r = recommend(&an, Goal::Loud);
        assert!(r.preset.target_lufs < -10.0, "{:?}", r.reasons);
    }

    #[test]
    fn preset_yaml_roundtrip() {
        let p = Preset::default();
        let q = Preset::from_yaml(&p.to_yaml()).unwrap();
        assert_eq!(p.target_lufs, q.target_lufs);
    }
}
