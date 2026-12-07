use super::{Error, Result, SensorPacket, SensorResponse};

sensor_bool!(
    /// TODO:
    CliffLeft,
    CliffLeft
);

sensor_bool!(
    /// TODO:
    CliffFrontLeft,
    CliffFrontLeft
);

sensor_bool!(
    /// TODO:
    CliffFrontRight,
    CliffFrontRight
);

sensor_bool!(
    /// TODO:
    CliffRight,
    CliffRight
);

sensor_int!(
    /// TODO:
    CliffLeftSignal,
    CliffLeftSignal,
    u16
);

sensor_int!(
    /// TODO:
    CliffFrontLeftSignal,
    CliffFrontLeftSignal,
    u16
);

sensor_int!(
    /// TODO:
    CliffFrontRightSignal,
    CliffFrontRightSignal,
    u16
);

sensor_int!(
    /// TODO:
    CliffRightSignal,
    CliffRightSignal,
    u16
);
