use thiserror::Error;

#[derive(Debug, Error)]
pub enum GlyphRayError {
    #[error("terminal error: {0}")]
    Terminal(String),
    #[error("invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: usize, height: usize },
    #[error("render aborted")]
    Aborted,
}

pub type Result<T> = std::result::Result<T, GlyphRayError>;
