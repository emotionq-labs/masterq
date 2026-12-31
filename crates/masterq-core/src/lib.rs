//! masterq-core: loudness measurement and mastering DSP for music releases.
pub mod analysis;
pub mod audio;
pub mod dsp;
pub mod encode;
pub mod error;
pub mod measure;
pub mod pipeline;
pub mod preset;
pub mod resample;
pub mod tags;

pub use analysis::{analyze, recommend, recommend_album, Analysis, Goal, Recommendation};
pub use audio::{Audio, BitDepth};
pub use encode::{EncodeOptions, OutputFormat};
pub use error::{Error, Result};
pub use measure::{measure, Loudness};
pub use pipeline::{master_album, master_track, AlbumOptions, AlbumReport, TrackReport};
pub use preset::Preset;
pub use resample::resample;
pub use tags::{MetadataReport, SourceTags};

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

    /// Decaying noise hits over a quiet tone: broadband transients with many
    /// inter-sample peaks, so a loud target needs real limiting.
    fn percussive(fs: u32, secs: f64) -> Audio {
        let mut seed = 0x2545_f491_u32;
        let hit = fs as usize / 2;
        let mut a = tone(fs, secs, 0.1);
        for c in &mut a.channels {
            for (i, s) in c.iter_mut().enumerate() {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let noise = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                let decay = (-((i % hit) as f32) / (0.05 * fs as f32)).exp();
                *s += 0.8 * noise * decay;
            }
        }
        a
    }

    #[test]
    fn loud_target_is_reached_on_transient_material() {
        let a = percussive(48000, 10.0);
        let p = Preset::builtin("loud").unwrap();
        let (_, rep) = master_track(&a, &p, "t").unwrap();
        assert!(
            (rep.after.integrated_lufs - p.target_lufs).abs() <= 0.5,
            "{:?}",
            rep.after
        );
        // Just under the ceiling: not above it, and without giving up headroom.
        assert!(
            rep.after.true_peak_dbtp <= p.true_peak_dbtp
                && rep.after.true_peak_dbtp > p.true_peak_dbtp - 0.1,
            "{:?}",
            rep.after
        );
        assert!(rep.pass);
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
    fn resample_keeps_duration_level_and_pitch() {
        let src = tone(44100, 4.0, 0.3);
        let out = resample(&src, 48000).unwrap();
        assert_eq!(out.sample_rate, 48000);
        assert_eq!(out.channels.len(), 2);
        assert!(
            (out.frames() as i64 - 4 * 48000).abs() <= 2,
            "frames {}",
            out.frames()
        );
        // Loudness of a steady tone must be unchanged by resampling.
        let (a, b) = (measure(&src).unwrap(), measure(&out).unwrap());
        assert!(
            (a.integrated_lufs - b.integrated_lufs).abs() < 0.05,
            "{a:?} vs {b:?}"
        );
        // Pitch: count rising zero crossings of the 220 Hz left channel in the middle second.
        let l = &out.channels[0][48000..2 * 48000];
        let zc = l.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!((zc as i64 - 220).abs() <= 1, "zero crossings {zc}");
        // Same rate is a no-op.
        assert_eq!(resample(&src, 44100).unwrap().frames(), src.frames());
    }

    #[test]
    fn album_concat_with_mixed_rates_uses_highest_rate() {
        use crate::audio;
        let dir = tempfile::tempdir().unwrap();
        for (name, sr) in [("01_a.wav", 44100u32), ("02_b.wav", 48000)] {
            audio::write_wav(
                &dir.path().join(name),
                &tone(sr, 8.0, 0.2),
                BitDepth::B24,
                true,
            )
            .unwrap();
        }
        let out = dir.path().join("out");
        let p = Preset::default();
        let mixed = AlbumOptions {
            concat: true,
            dry_run: false,
        };
        let rep = master_album(dir.path(), &out, &p, &mixed, |_, _, _| {}).unwrap();
        assert_eq!(rep.sample_rate_hz, Some(48000));
        assert_eq!(rep.tracks[0].resampled_from_hz, Some(44100));
        assert_eq!(rep.tracks[1].resampled_from_hz, None);
        let c = audio::read(&out.join("00_album_continuous.wav")).unwrap();
        assert_eq!(c.sample_rate, 48000);
        // Without --concat each track keeps its own rate.
        let out2 = dir.path().join("out2");
        let sep = AlbumOptions {
            concat: false,
            dry_run: false,
        };
        let rep2 = master_album(dir.path(), &out2, &p, &sep, |_, _, _| {}).unwrap();
        assert_eq!(rep2.sample_rate_hz, None);
        assert_eq!(
            audio::read(&out2.join("01_a.wav")).unwrap().sample_rate,
            44100
        );
        // An explicit preset rate wins.
        let q = Preset {
            sample_rate: 96000,
            ..Preset::default()
        };
        let out3 = dir.path().join("out3");
        let rep3 = master_album(dir.path(), &out3, &q, &sep, |_, _, _| {}).unwrap();
        assert_eq!(rep3.sample_rate_hz, Some(96000));
        assert_eq!(
            audio::read(&out3.join("02_b.wav")).unwrap().sample_rate,
            96000
        );
    }

    #[test]
    fn preset_rejects_bad_sample_rate() {
        let p = Preset {
            sample_rate: 100,
            ..Preset::default()
        };
        assert!(p.validate().is_err());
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
