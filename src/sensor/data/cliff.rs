use super::{Error, Result, SensorPacket, SensorResponse};

sensor_bool!(
    /// The state of the cliff sensor on the left side of the robot
    CliffLeft,
    CliffLeft
);

sensor_bool!(
    /// The state of the cliff sensor on the front left of the robot
    CliffFrontLeft,
    CliffFrontLeft
);

sensor_bool!(
    /// The state of the cliff sensor on the front right of the robot
    CliffFrontRight,
    CliffFrontRight
);

sensor_bool!(
    /// The state of the cliff sensor on the right side of the robot
    CliffRight,
    CliffRight
);

sensor_int!(
    /// The strength of the cliff left signal
    CliffLeftSignal,
    CliffLeftSignal,
    u16
);

sensor_int!(
    /// The strength of the cliff front left signal
    CliffFrontLeftSignal,
    CliffFrontLeftSignal,
    u16
);

sensor_int!(
    /// The strength of the cliff front right signal
    CliffFrontRightSignal,
    CliffFrontRightSignal,
    u16
);

sensor_int!(
    /// The strength of the cliff right signal
    CliffRightSignal,
    CliffRightSignal,
    u16
);
