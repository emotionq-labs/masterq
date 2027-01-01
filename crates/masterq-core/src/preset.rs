//! YAML mastering presets.
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    /// Target integrated loudness (LUFS).
    pub target_lufs: f64,
    /// True-peak ceiling (dBTP).
    pub true_peak_dbtp: f64,
    /// High-pass cutoff Hz (0 disables).
    pub highpass_hz: f64,
    /// Mono-ize content below this frequency Hz (0 disables).
    pub mono_below_hz: f64,
    /// Gentle single-band compressor (threshold dBFS, 0 ratio disables).
    pub comp_threshold_db: f64,
    pub comp_ratio: f64,
    pub comp_attack_ms: f64,
    pub comp_release_ms: f64,
    /// Low/high shelf tilt in dB (positive brightens). 0 disables.
    pub tilt_db: f64,
    pub limiter_lookahead_ms: f64,
    pub limiter_release_ms: f64,
    /// Silence between tracks in album mode (seconds).
    pub gap_secs: f64,
    /// Max allowed inter-track loudness deviation (LU).
    pub match_tolerance_lu: f64,
    pub fade_in_secs: f64,
    pub fade_out_secs: f64,
    /// Output bit depth: "16", "24" or "32f".
    pub bit_depth: String,
    pub dither: bool,
    /// Output container: "wav", "flac" or "mp3" (mp3 needs a build with the `mp3` feature).
    pub output_format: String,
    /// MP3 constant bitrate in kbps.
    pub mp3_kbps: u32,
    /// Copy the cover art and tags of MP3 sources to the output.
    pub keep_metadata: bool,
    /// Output sample rate in Hz. 0 keeps each input's own rate (album `--concat` with
    /// mixed rates then converts everything to the highest rate found).
    pub sample_rate: u32,
}

impl Default for Preset {
    fn default() -> Self {
        Self {
            name: "streaming".into(),
            target_lufs: -14.0,
            true_peak_dbtp: -1.0,
            highpass_hz: 30.0,
            mono_below_hz: 120.0,
            comp_threshold_db: -18.0,
            comp_ratio: 1.8,
            comp_attack_ms: 30.0,
            comp_release_ms: 200.0,
            tilt_db: 0.0,
            limiter_lookahead_ms: 5.0,
            limiter_release_ms: 80.0,
            gap_secs: 2.0,
            match_tolerance_lu: 1.0,
            fade_in_secs: 0.0,
            fade_out_secs: 0.0,
            bit_depth: "24".into(),
            dither: true,
            output_format: "wav".into(),
            mp3_kbps: 320,
            keep_metadata: true,
            sample_rate: 0,
        }
    }
}

impl Preset {
    pub fn from_yaml(s: &str) -> Result<Self> {
        let p: Preset = serde_yaml::from_str(s).map_err(|e| Error::Preset(e.to_string()))?;
        p.validate()?;
        Ok(p)
    }
    pub fn load(path: &Path) -> Result<Self> {
        Self::from_yaml(&std::fs::read_to_string(path)?)
    }
    pub fn to_yaml(&self) -> String {
        serde_yaml::to_string(self).unwrap_or_default()
    }
    pub fn validate(&self) -> Result<()> {
        let bad = |m: &str| Err(Error::Preset(m.to_string()));
        if !(-40.0..=0.0).contains(&self.target_lufs) {
            return bad("target_lufs must be within -40..0");
        }
        if self.true_peak_dbtp > 0.0 {
            return bad("true_peak_dbtp must be <= 0");
        }
        if self.gap_secs < 0.0 || self.match_tolerance_lu < 0.0 {
            return bad("gap_secs and match_tolerance_lu must be >= 0");
        }
        if crate::audio::BitDepth::parse(&self.bit_depth).is_none() {
            return bad("bit_depth must be 16, 24 or 32f");
        }
        if crate::encode::OutputFormat::parse(&self.output_format).is_none() {
            return bad("output_format must be wav, flac or mp3");
        }
        if self.sample_rate != 0 && !(8_000..=384_000).contains(&self.sample_rate) {
            return bad("sample_rate must be 0 (keep) or within 8000..384000");
        }
        Ok(())
    }
    /// Built-in presets (name, yaml-free constructors).
    pub fn builtin(name: &str) -> Option<Self> {
        let base = Self::default();
        match name {
            "streaming" => Some(base),
            "loud" => Some(Self {
                name: "loud".into(),
                target_lufs: -10.0,
                comp_ratio: 2.2,
                ..base
            }),
            "warm" => Some(Self {
                name: "warm".into(),
                target_lufs: -12.0,
                tilt_db: -1.0,
                ..base
            }),
            _ => None,
        }
    }
    pub fn builtin_names() -> &'static [&'static str] {
        &["streaming", "loud", "warm"]
    }
}
