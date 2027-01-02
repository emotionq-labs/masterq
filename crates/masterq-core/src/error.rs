use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("audio decode error: {0}")]
    Decode(String),
    #[error("audio encode error: {0}")]
    Encode(String),
    #[error("preset error: {0}")]
    Preset(String),
    #[error("measurement error: {0}")]
    Measure(String),
    #[error("no audio files in {0}")]
    NoAudio(String),
    #[error("input is silent; cannot reach target loudness")]
    Silent,
    #[error("cannot concat tracks with different sample rate/channels")]
    MixedFormats,
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, Error>;
