//! Reasons and warnings of a recommendation: what was decided plus the numbers behind it.
//!
//! A [`Note`] displays as an English sentence. Callers that show other languages use its `kind` and
//! `values` with their own text.
use serde::{Serialize, Serializer};
use std::fmt;

macro_rules! note_kinds {
    ($($kind:ident = $text:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
        #[serde(rename_all = "snake_case")]
        pub enum NoteKind { $($kind),* }

        impl NoteKind {
            pub const ALL: &'static [NoteKind] = &[$(NoteKind::$kind),*];

            /// English text; `{0}`, `{1}`, ... stand for the values.
            pub fn template(self) -> &'static str {
                match self { $(NoteKind::$kind => $text),* }
            }
        }
    };
}

note_kinds! {
    TargetCapped = "target {0} -> {1} LUFS: reaching {0} would need ~{2} dB limiting (PLR {3} dB); capped at {4} dB to protect transients",
    TargetForGoal = "target {0} LUFS for goal; needs only ~{1} dB limiting",
    TruePeakCeiling = "true-peak ceiling {0} dBTP: safe margin for lossy codec conversion on streaming platforms",
    HighpassOff = "high-pass off: negligible sub-30Hz energy ({0} dB)",
    Highpass = "high-pass {0} Hz: sub-30Hz energy {1} dB relative to total",
    BassMonoOff = "bass-mono off: low end already near mono (side {0} dB)",
    BassMono = "bass-mono below {0} Hz: low-band side energy {1} dB",
    CompressorWide = "compressor 2.0:1 @ {0} dB: wide dynamics (PLR {1} dB, LRA {2} LU)",
    CompressorModerate = "compressor 1.5:1 @ {0} dB: moderate dynamics (PLR {1} dB)",
    CompressorOff = "compressor off: already dense (PLR {0} dB)",
    TiltDark = "tilt +1.0 dB: dark balance (high/mid {0} dB)",
    TiltBright = "tilt -1.0 dB: bright balance (high/mid {0} dB)",
    TiltBalanced = "tilt 0: balanced (high/mid {0} dB)",
    AlbumTarget = "album target {0} LUFS = most conservative per-track target (goal {1}); deviation across tracks is then removed by loudness matching",
    AlbumSpread = "source loudness spread {0} LU ({1}..{2}); will be matched",
    AlbumShared = "high-pass / bass-mono / compression use the strictest per-track need; tilt kept 0 so album tone is not altered per track",
    Clipped = "{0} clipped runs (>=3 samples at full scale): source is already distorted; re-export with headroom",
    DcOffset = "DC offset {0}: high-pass will remove it",
    OutOfPhase = "L/R correlation {0} < 0: phase problems, will collapse in mono",
    VeryWide = "L/R correlation {0}: very wide, check mono compatibility",
    Unmeasurable = "silent or too short to measure loudness",
    LowSampleRate = "sample rate {0} Hz is below 44.1 kHz",
    LeadingSilence = "{0}s leading silence",
    TrailingSilence = "{0}s trailing silence",
}

#[derive(Clone, Debug, Serialize)]
pub struct Note {
    pub kind: NoteKind,
    /// Numbers of the sentence, already rounded for display.
    pub values: Vec<String>,
    /// The track it is about, in album recommendations.
    pub file: Option<String>,
}

impl Note {
    /// `values` are pairs of a number and its decimals.
    pub(crate) fn new(kind: NoteKind, values: &[(f64, usize)]) -> Self {
        Self {
            kind,
            values: values.iter().map(|(v, d)| format!("{v:.d$}")).collect(),
            file: None,
        }
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}: ")?;
        }
        let mut text = self.kind.template().to_string();
        for (i, v) in self.values.iter().enumerate() {
            text = text.replace(&format!("{{{i}}}"), v);
        }
        f.write_str(&text)
    }
}

/// Serialize notes as their English sentences, the format of the CLI's `--json`.
pub(crate) fn as_text<S: Serializer>(notes: &[Note], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(notes.iter().map(Note::to_string))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_values_and_file() {
        let mut n = Note::new(
            NoteKind::TargetCapped,
            &[(-14.0, 1), (-16.0, 1), (18.04, 1), (31.0, 1), (5.0, 0)],
        );
        let text = "target -14.0 -> -16.0 LUFS: reaching -14.0 would need ~18.0 dB limiting (PLR 31.0 dB); capped at 5 dB to protect transients";
        assert_eq!(n.to_string(), text);
        n.file = Some("a {1}.wav".into());
        assert_eq!(n.to_string(), format!("a {{1}}.wav: {text}"));
    }
}
