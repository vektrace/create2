use super::{Error, Result, SensorPacket, SensorResponse};

sensor_int!(
    /// The velocity most recently requested
    RequestedVelocity,
    RequestedVelocity,
    i16
);

sensor_int!(
    /// The radius most recently requested
    RequestedRadius,
    RequestedRadius,
    i16
);

sensor_int!(
    /// The right wheel velocity most recently requested
    RequestedRightVelocity,
    RequestedRightVelocity,
    i16
);

sensor_int!(
    /// The left wheel velocity most recently requested
    RequestedLeftVelocity,
    RequestedLeftVelocity,
    i16
);
