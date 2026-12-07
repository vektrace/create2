use super::{Error, Result, SensorPacket, SensorResponse};

sensor_bits!(
    /// TODO:
    LightBumper,
    LightBumper {
        right: 5,
        front_right: 4,
        center_right: 3,
        center_left: 2,
        front_left: 1,
        left: 0,
    }
);

sensor_int!(
    /// TODO:
    LightBumpLeftSignal,
    LightBumpLeftSignal,
    u16
);

sensor_int!(
    /// TODO:
    LightBumpFrontLeftSignal,
    LightBumpFrontLeftSignal,
    u16
);

sensor_int!(
    /// TODO:
    LightBumpCenterLeftSignal,
    LightBumpCenterLeftSignal,
    u16
);

sensor_int!(
    /// TODO:
    LightBumpCenterRightSignal,
    LightBumpCenterRightSignal,
    u16
);

sensor_int!(
    /// TODO:
    LightBumpFrontRightSignal,
    LightBumpFrontRightSignal,
    u16
);

sensor_int!(
    /// TODO:
    LightBumpRightSignal,
    LightBumpRightSignal,
    u16
);
