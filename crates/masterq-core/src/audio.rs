//! Audio buffer plus decode (WAV/FLAC/MP3/AAC/OGG...) and WAV encode.
use crate::error::{Error, Result};
use std::path::Path;

/// Planar f32 audio in the range [-1.0, 1.0] (may exceed it before limiting).
#[derive(Clone, Debug)]
pub struct Audio {
    pub sample_rate: u32,
    pub channels: Vec<Vec<f32>>,
}

impl Audio {
    pub fn new(sample_rate: u32, channels: Vec<Vec<f32>>) -> Self {
        Self {
            sample_rate,
            channels,
        }
    }
    pub fn silence(sample_rate: u32, channels: usize, frames: usize) -> Self {
        Self {
            sample_rate,
            channels: vec![vec![0.0; frames]; channels],
        }
    }
    pub fn frames(&self) -> usize {
        self.channels.first().map_or(0, |c| c.len())
    }
    /// Peak level (0 to 1 is silence to full scale) of `bins` equal slices, over all channels.
    pub fn waveform(&self, bins: usize) -> Vec<f32> {
        let n = self.frames();
        (0..bins)
            .map(|b| {
                let (start, end) = (b * n / bins, (b + 1) * n / bins);
                self.channels
                    .iter()
                    .flat_map(|c| &c[start..end])
                    .fold(0f32, |max, s| max.max(s.abs()))
            })
            .collect()
    }
    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / self.sample_rate.max(1) as f64
    }
    pub fn interleaved(&self) -> Vec<f32> {
        let n = self.frames();
        let c = self.channels.len();
        let mut out = Vec::with_capacity(n * c);
        for i in 0..n {
            for ch in &self.channels {
                out.push(ch[i]);
            }
        }
        out
    }
    pub fn apply_gain_db(&mut self, db: f64) {
        let g = 10f64.powf(db / 20.0) as f32;
        for ch in &mut self.channels {
            for s in ch {
                *s *= g;
            }
        }
    }
    /// Append `secs` of silence.
    pub fn append_silence(&mut self, secs: f64) {
        let n = (secs * self.sample_rate as f64).round() as usize;
        for ch in &mut self.channels {
            ch.extend(std::iter::repeat_n(0.0, n));
        }
    }
    pub fn append(&mut self, other: &Audio) {
        for (a, b) in self.channels.iter_mut().zip(&other.channels) {
            a.extend_from_slice(b);
        }
    }
    /// Linear fade in/out (seconds). 0 disables.
    pub fn fade(&mut self, fade_in: f64, fade_out: f64) {
        let n = self.frames();
        let fi = ((fade_in * self.sample_rate as f64) as usize).min(n);
        let fo = ((fade_out * self.sample_rate as f64) as usize).min(n);
        for ch in &mut self.channels {
            for (i, s) in ch.iter_mut().take(fi).enumerate() {
                *s *= i as f32 / fi as f32;
            }
            for i in 0..fo {
                ch[n - 1 - i] *= i as f32 / fo as f32;
            }
        }
    }
}

/// Read only the container header and return the sample rate (no decoding).
pub fn probe_sample_rate(path: &Path) -> Result<u32> {
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let file = std::fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| Error::Decode(format!("{}: {e}", path.display())))?;
    format
        .default_track(TrackType::Audio)
        .and_then(|t| t.codec_params.as_ref())
        .and_then(|p| p.audio())
        .and_then(|a| a.sample_rate)
        .ok_or_else(|| Error::Decode(format!("no sample rate in {}", path.display())))
}

pub fn read(path: &Path) -> Result<Audio> {
    read_with_progress(path, |_| {})
}

/// Like [`read`], calling `progress` with the decoded share of the file (0 to 1). Files that do not
/// state their length report nothing until the end.
pub fn read_with_progress(path: &Path, mut progress: impl FnMut(f64)) -> Result<Audio> {
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::errors::Error as SErr;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let file = std::fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| Error::Decode(format!("{}: {e}", path.display())))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| Error::Decode("no audio track".into()))?;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| Error::Decode("missing codec parameters".into()))?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|e| Error::Decode(e.to_string()))?;
    let track_id = track.id;
    let total = track.num_frames.filter(|&n| n > 0);

    let mut sample_rate = 0u32;
    let mut chans: Vec<Vec<f32>> = Vec::new();
    let mut buf: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(e) => return Err(Error::Decode(e.to_string())),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(ab) => {
                let spec = ab.spec();
                sample_rate = spec.rate();
                let nch = spec.channels().count();
                if chans.is_empty() {
                    chans = vec![Vec::new(); nch];
                }
                buf.resize(ab.samples_interleaved(), 0.0);
                ab.copy_to_slice_interleaved(&mut buf);
                for frame in buf.chunks_exact(nch) {
                    for (c, s) in frame.iter().enumerate() {
                        chans[c].push(*s);
                    }
                }
                if let Some(total) = total {
                    progress((chans[0].len() as f64 / total as f64).min(1.0));
                }
            }
            Err(SErr::DecodeError(_)) => continue,
            Err(e) => return Err(Error::Decode(e.to_string())),
        }
    }
    if chans.is_empty() || sample_rate == 0 {
        return Err(Error::Decode(format!(
            "no audio decoded: {}",
            path.display()
        )));
    }
    progress(1.0);
    Ok(Audio {
        sample_rate,
        channels: chans,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitDepth {
    B16,
    B24,
    F32,
}

impl BitDepth {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "16" => Some(Self::B16),
            "24" => Some(Self::B24),
            "32f" | "32" => Some(Self::F32),
            _ => None,
        }
    }
}

/// Quantize to interleaved integer samples (16 or 24-bit range) with optional TPDF dither.
pub fn quantize(audio: &Audio, depth: BitDepth, dither: bool) -> Vec<i32> {
    let max = if depth == BitDepth::B16 {
        32767.0
    } else {
        8_388_607.0
    };
    let mut rng: u32 = 0x1234_5678;
    let mut rnd = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        (rng as f32 / u32::MAX as f32) - 0.5
    };
    let n = audio.frames();
    let mut out = Vec::with_capacity(n * audio.channels.len());
    for i in 0..n {
        for ch in &audio.channels {
            let d = if dither { (rnd() + rnd()) / max } else { 0.0 };
            out.push(((ch[i] + d).clamp(-1.0, 1.0) * max).round() as i32);
        }
    }
    out
}

/// Write WAV. 16/24-bit use TPDF dither (deterministic seed) when `dither` is true.
pub fn write_wav(path: &Path, audio: &Audio, depth: BitDepth, dither: bool) -> Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let (bits, fmt) = match depth {
        BitDepth::B16 => (16, hound::SampleFormat::Int),
        BitDepth::B24 => (24, hound::SampleFormat::Int),
        BitDepth::F32 => (32, hound::SampleFormat::Float),
    };
    let spec = hound::WavSpec {
        channels: audio.channels.len() as u16,
        sample_rate: audio.sample_rate,
        bits_per_sample: bits,
        sample_format: fmt,
    };
    let mut w = hound::WavWriter::create(path, spec).map_err(|e| Error::Encode(e.to_string()))?;
    let enc = |e: hound::Error| Error::Encode(e.to_string());
    if depth == BitDepth::F32 {
        for s in audio.interleaved() {
            w.write_sample(s).map_err(enc)?;
        }
    } else {
        for v in quantize(audio, depth, dither) {
            w.write_sample(v).map_err(enc)?;
        }
    }
    w.finalize().map_err(enc)
}
