//! masterq-core: loudness measurement and mastering DSP for music releases.
pub mod analysis;
pub mod audio;
pub mod dsp;
pub mod encode;
pub mod error;
pub mod measure;
pub mod pipeline;
pub mod preset;

pub use analysis::{analyze, recommend, recommend_album, Analysis, Goal, Recommendation};
pub use audio::{Audio, BitDepth};
pub use encode::{EncodeOptions, OutputFormat};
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

    #[test]
    fn flac_roundtrip_is_lossless_vs_wav() {
        use crate::audio::{self, Audio, BitDepth};
        use crate::encode::{self, EncodeOptions, OutputFormat};
        let sr = 48000u32;
        let n = sr as usize * 3;
        let l: Vec<f32> = (0..n).map(|i| 0.5 * (i as f32 * 0.05).sin()).collect();
        let r: Vec<f32> = (0..n).map(|i| 0.3 * (i as f32 * 0.031).sin()).collect();
        let a = Audio {
            sample_rate: sr,
            channels: vec![l, r],
        };
        let dir = tempfile::tempdir().unwrap();
        let mk = |f, name: &str| {
            let p = dir.path().join(name);
            let o = EncodeOptions {
                format: f,
                depth: BitDepth::B24,
                dither: true,
                mp3_kbps: 320,
            };
            encode::write(&p, &a, &o).unwrap();
            audio::read(&p).unwrap()
        };
        let w = mk(OutputFormat::Wav, "a.wav");
        let f = mk(OutputFormat::Flac, "a.flac");
        assert_eq!(w.frames(), f.frames());
        assert_eq!(w.channels, f.channels);
    }

    #[cfg(feature = "mp3")]
    #[test]
    fn mp3_encodes_and_decodes() {
        use crate::audio::{self, Audio, BitDepth};
        use crate::encode::{self, EncodeOptions, OutputFormat};
        let n = 48000 * 2;
        let s: Vec<f32> = (0..n).map(|i| 0.4 * (i as f32 * 0.05).sin()).collect();
        let a = Audio {
            sample_rate: 48000,
            channels: vec![s.clone(), s],
        };
        let p = tempfile::tempdir().unwrap().keep().join("a.mp3");
        let o = EncodeOptions {
            format: OutputFormat::Mp3,
            depth: BitDepth::B24,
            dither: false,
            mp3_kbps: 192,
        };
        encode::write(&p, &a, &o).unwrap();
        let d = audio::read(&p).unwrap();
        assert_eq!(d.channels.len(), 2);
        assert!(d.frames() > 48000);
    }
}
