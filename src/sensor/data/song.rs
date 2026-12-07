use super::{Error, Result, SensorPacket, SensorResponse};

sensor_int!(
    /// The currently selected song
    SongNumber,
    SongNumber,
    u8
);

sensor_bool!(
    /// Whether a song is currently playing
    SongPlaying,
    SongPlaying
);
