use std::io;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    /// The velocity is not in the range of -500 - 500 mm/s.
    #[error("invalid velocity")]
    InvalidVelocity,
    /// The radius is not in the range of -2000 - 2000 mm.
    #[error("invalid radius")]
    InvalidRadius,
    /// PWM is not in the range of -255 - 255.
    #[error("invalid pwm")]
    InvalidPWM,
    /// The character is not in the range of U+0020 (Space) to U+007E (~).
    #[error("char is not in the valid range of U+0020 to U+007E")]
    CharOutOfRange,
    /// The song passed into [`Create::song`](crate::Create::song) is longer than 16 notes.
    #[error("song is longer than 16 notes")]
    SongTooLong,
}
