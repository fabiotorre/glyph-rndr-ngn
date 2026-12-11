use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GlyphRndrNgnError {
    #[error("terminal error: {0}")]
    Terminal(String),
    #[error("invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: usize, height: usize },
    #[error("cannot read {}: {source}", .path.display())]
    AssetIo {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The file was read, but its contents are malformed or unusable.
    #[error("invalid asset {}: {message}", .path.display())]
    AssetParse { path: PathBuf, message: String },
    #[error("render aborted")]
    Aborted,
}

pub type Result<T> = std::result::Result<T, GlyphRndrNgnError>;
