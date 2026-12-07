use super::{Error, Result, SensorPacket, SensorResponse};

sensor_int!(
    /// The current being drawn by the left wheel motor
    LeftMotorCurrent,
    LeftMotorCurrent,
    i16
);

sensor_int!(
    /// The current being drawn by the right wheel motor
    RightMotorCurrent,
    RightMotorCurrent,
    i16
);

sensor_int!(
    /// The current being drawn by the main brush motor
    MainBrushMotorCurrent,
    MainBrushMotorCurrent,
    i16
);

sensor_int!(
    /// The current being drawn by the side brush motor
    SideBrushMotorCurrent,
    SideBrushMotorCurrent,
    i16
);
