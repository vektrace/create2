use crate::sensor::SensorPacket;
use std::{io, time::Duration};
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
    /// Sensor values were requested too fast, a delay of at least 15 ms between sensor requests is
    /// required.
    #[error(
        "sensor values have been requested too fast, please wait {} ms before retrying", remaining.as_millis()
    )]
    SensorRateLimit { remaining: Duration },
    /// The data read from the sensor cannot be decoded.
    #[error("failed to decode sensor data")]
    InvalidSensorData,
    /// Too many sensors were requested, maximum 255.
    #[error("{count} sensors requested, maximum is 255")]
    TooManySensorsRequested { count: usize },
    /// The checksum of a streamed sensor packet did not match the data.
    #[error("stream checksum mismatch (expected {expected}, got {got})")]
    StreamChecksumMismatch { expected: u8, got: u8 },
    /// A streamed sensor packet was invalid.
    #[error("invalid stream packet")]
    InvalidStreamPacket(u8),
    /// A different packet was expected.
    #[error("unexpected stream packet")]
    UnexpectedStreamPacket {
        expected: SensorPacket,
        got: SensorPacket,
    },
    /// The length of a streamed sensor packet did not match the expected one.
    #[error("invalid stream length (expected {expected}, got {got})")]
    InvalidStreamLength { expected: usize, got: usize },
}
