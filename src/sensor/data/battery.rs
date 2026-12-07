use super::{Error, Result, SensorPacket, SensorResponse};

sensor_enum!(
    /// TODO:
    ChargingState,
    ChargingState {
        NotCharging: 0,
        ReconditioningCharging: 1,
        FullCharging: 2,
        TrickleCharging: 3,
        Waiting: 4,
        ChargingFaultCondition: 5,
    }
);

sensor_int!(
    /// TODO:
    Voltage,
    Voltage,
    u16
);

sensor_int!(
    /// TODO:
    Current,
    Current,
    i16
);

sensor_int!(
    /// TODO:
    Temperature,
    Temperature,
    i8
);

sensor_int!(
    /// TODO:
    BatteryCharge,
    BatteryCharge,
    u16
);

sensor_int!(
    /// TODO:
    BatteryCapacity,
    BatteryCapacity,
    u16
);
