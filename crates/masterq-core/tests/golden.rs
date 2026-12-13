//! Golden regression tests for the mastering chain.
//!
//! Inputs are synthesized deterministically (no binary fixtures), so results are
//! reproducible on every platform. Expected values are recorded from a known-good
//! build; the tolerances absorb floating-point differences across targets but fail
//! on a real change in DSP behaviour. When a DSP change is intentional, re-record
//! the values with `MASTERQ_PRINT_GOLDEN=1 cargo test -p masterq-core --test golden -- --nocapture`.
use masterq_core::{master_track, measure, Audio, Preset};
use std::f64::consts::PI;

const FS: u32 = 44_100;

/// Deterministic xorshift noise in [-1, 1).
struct Noise(u64);
impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 52) as f64 * 2.0 - 1.0
    }
}

/// A small "song": chord pad, decorrelated noise hats, kick bursts with wide bass.
fn song(secs: f64) -> Audio {
    let n = (FS as f64 * secs) as usize;
    let mut rng = Noise(0x9E37_79B9_7F4A_7C15);
    let (mut l, mut r) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let (mut lp_l, mut lp_r) = (0.0f64, 0.0f64);
    for i in 0..n {
        let t = i as f64 / FS as f64;
        let pad: f64 = [220.0, 277.18, 329.63]
            .iter()
            .map(|f| (2.0 * PI * f * t).sin())
            .sum::<f64>()
            * 0.05;
        // Kick every 0.5 s: decaying 55 Hz sine, antiphase between channels (wide bass).
        let tk = t % 0.5;
        let env = (-tk * 14.0).exp();
        let kick = (2.0 * PI * 55.0 * tk).sin() * env * 0.5;
        // High-passed noise "hats", independent per channel.
        let (nl, nr) = (rng.next(), rng.next());
        lp_l += 0.15 * (nl - lp_l);
        lp_r += 0.15 * (nr - lp_r);
        let hat_env = (-(t % 0.25) * 30.0).exp();
        let (hl, hr) = ((nl - lp_l) * 0.12 * hat_env, (nr - lp_r) * 0.12 * hat_env);
        l.push((pad + kick + hl) as f32);
        r.push((pad - kick + hr) as f32);
    }
    Audio::new(FS, vec![l, r])
}

fn goertzel(x: &[f32], fs: u32, freq: f64) -> f64 {
    let w = 2.0 * PI * freq / fs as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, s) in x.iter().enumerate() {
        re += *s as f64 * (w * i as f64).cos();
        im += *s as f64 * (w * i as f64).sin();
    }
    (re * re + im * im).sqrt() / x.len() as f64
}

fn db(x: f64) -> f64 {
    20.0 * x.max(1e-12).log10()
}

fn print_golden() -> bool {
    std::env::var_os("MASTERQ_PRINT_GOLDEN").is_some()
}

/// (preset, expected output LUFS, expected TP dBTP, expected applied gain dB, expected LRA)
const GOLDEN: &[(&str, f64, f64, f64, f64)] = &[
    ("streaming", -14.01, -1.16, 5.79, 0.02),
    ("loud", -10.06, -1.01, 12.15, 0.07),
    ("warm", -12.06, -1.01, 8.23, 0.07),
];

#[test]
fn builtin_presets_match_recorded_values() {
    let input = song(6.0);
    for name in Preset::builtin_names() {
        let p = Preset::builtin(name).unwrap();
        let (out, rep) = master_track(&input, &p, "golden").unwrap();
        if print_golden() {
            println!(
                "(\"{name}\", {:.2}, {:.2}, {:.2}, {:.2}),",
                rep.after.integrated_lufs,
                rep.after.true_peak_dbtp,
                rep.gain_applied_db,
                rep.after.lra
            );
        }
        assert!(rep.pass, "{name}: report says FAIL: {rep:?}");
        assert_eq!(out.frames(), input.frames(), "{name}: length changed");
        assert_eq!(out.channels.len(), 2);
        assert!(
            out.channels.iter().flatten().all(|s| s.is_finite()),
            "{name}: non-finite sample"
        );
        let Some(g) = GOLDEN.iter().find(|g| g.0 == *name) else {
            if print_golden() {
                continue;
            }
            panic!("{name}: no golden values recorded");
        };
        let a = &rep.after;
        assert!(
            (a.integrated_lufs - g.1).abs() <= 0.1,
            "{name}: LUFS {} vs {}",
            a.integrated_lufs,
            g.1
        );
        assert!(
            (a.true_peak_dbtp - g.2).abs() <= 0.1,
            "{name}: TP {} vs {}",
            a.true_peak_dbtp,
            g.2
        );
        assert!(
            (rep.gain_applied_db - g.3).abs() <= 0.25,
            "{name}: gain {} vs {}",
            rep.gain_applied_db,
            g.3
        );
        assert!(
            (a.lra - g.4).abs() <= 0.5,
            "{name}: LRA {} vs {}",
            a.lra,
            g.4
        );
    }
}

#[test]
fn mastering_is_deterministic() {
    let input = song(6.0);
    let p = Preset::default();
    let (a, ra) = master_track(&input, &p, "x").unwrap();
    let (b, rb) = master_track(&input, &p, "x").unwrap();
    assert_eq!(a.channels, b.channels, "two runs differ");
    assert_eq!(ra.gain_applied_db, rb.gain_applied_db);
}

#[test]
fn does_not_modify_its_input() {
    let input = song(6.0);
    let before = input.channels.clone();
    let _ = master_track(&input, &Preset::default(), "x").unwrap();
    assert_eq!(input.channels, before);
}

#[test]
fn bass_below_cutoff_is_made_mono_without_losing_mono_bass() {
    // Wide bass (antiphase) and mono bass (in phase) at 60 Hz, plus a centered 1 kHz
    // reference. Compare relative to the 1 kHz mid so the overall gain cancels out.
    let n = FS as usize * 8;
    let tone = |f: f64| -> Vec<f32> {
        (0..n)
            .map(|i| (0.1 * (2.0 * PI * f * i as f64 / FS as f64).sin()) as f32)
            .collect()
    };
    let (bass, reference) = (tone(60.0), tone(1000.0));
    let mk = |sign: f32| {
        let l: Vec<f32> = bass
            .iter()
            .zip(&reference)
            .map(|(b, m)| sign * b + m)
            .collect();
        let r: Vec<f32> = bass
            .iter()
            .zip(&reference)
            .map(|(b, m)| -sign * b + m)
            .collect();
        Audio::new(FS, vec![l, r])
    };
    let part = |a: &Audio, sign: f32, f: f64| {
        let s: Vec<f32> = a.channels[0]
            .iter()
            .zip(&a.channels[1])
            .map(|(x, y)| (x + sign * y) * 0.5)
            .collect();
        db(goertzel(&s, FS, f))
    };

    // Wide bass: only side content at 60 Hz.
    let (wide_in, p) = (mk(1.0), Preset::default());
    let (wide_out, _) = master_track(&wide_in, &p, "x").unwrap();
    let side_drop = (part(&wide_in, -1.0, 60.0) - part(&wide_in, 1.0, 1000.0))
        - (part(&wide_out, -1.0, 60.0) - part(&wide_out, 1.0, 1000.0));
    assert!(
        side_drop > 18.0,
        "60 Hz side only dropped {side_drop:.1} dB"
    );

    // Mono bass: in-phase 60 Hz must keep its level relative to the reference.
    let mono_in = Audio::new(
        FS,
        vec![
            bass.iter().zip(&reference).map(|(b, m)| b + m).collect(),
            bass.iter().zip(&reference).map(|(b, m)| b + m).collect(),
        ],
    );
    let (mono_out, _) = master_track(&mono_in, &p, "x").unwrap();
    let kept = (part(&mono_out, 1.0, 60.0) - part(&mono_out, 1.0, 1000.0))
        - (part(&mono_in, 1.0, 60.0) - part(&mono_in, 1.0, 1000.0));
    assert!(kept.abs() < 1.5, "mono 60 Hz bass changed by {kept:.1} dB");
}

#[test]
fn infrasonic_content_is_removed_by_the_highpass() {
    let n = FS as usize * 8;
    let tone = |f: f64, a: f64| -> Vec<f32> {
        (0..n)
            .map(|i| (a * (2.0 * PI * f * i as f64 / FS as f64).sin()) as f32)
            .collect()
    };
    let (sub, mid) = (tone(10.0, 0.2), tone(1000.0, 0.2));
    let mix: Vec<f32> = sub.iter().zip(&mid).map(|(x, y)| x + y).collect();
    let input = Audio::new(FS, vec![mix.clone(), mix]);
    let (out, _) = master_track(&input, &Preset::default(), "x").unwrap();
    let rel = |a: &Audio| {
        db(goertzel(&a.channels[0], FS, 10.0)) - db(goertzel(&a.channels[0], FS, 1000.0))
    };
    assert!(
        rel(&out) < rel(&input) - 12.0,
        "10 Hz only dropped {:.1} dB",
        rel(&input) - rel(&out)
    );
}

#[test]
fn silent_input_is_rejected_not_amplified() {
    let input = Audio::silence(FS, 2, FS as usize * 4);
    assert!(master_track(&input, &Preset::default(), "silent").is_err());
}

#[test]
fn already_mastered_output_is_stable() {
    // Re-mastering the output with the same preset should barely move it.
    let p = Preset::default();
    let (once, _) = master_track(&song(8.0), &p, "x").unwrap();
    let (twice, rep) = master_track(&once, &p, "x").unwrap();
    assert!(rep.pass);
    let (m1, m2) = (measure(&once).unwrap(), measure(&twice).unwrap());
    assert!((m1.integrated_lufs - m2.integrated_lufs).abs() <= 0.2);
}
