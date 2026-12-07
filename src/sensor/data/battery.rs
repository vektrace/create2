use super::{Error, Result, SensorPacket, SensorResponse};

sensor_enum!(
    /// The robot's current charging state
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
    /// The voltage of the robot's battery in millivolts (mV)
    Voltage,
    Voltage,
    u16
);

sensor_int!(
    /// The current in milliamps (mA) flowing into or out of the robot's battery
    ///
    /// Negative currents indicate that the current is flowing out of the battery, positive currents
    /// indicate that the current is flowing into the battery.
    Current,
    Current,
    i16
);

sensor_int!(
    /// The temperature of the robot's battery in degrees Celsius
    Temperature,
    Temperature,
    i8
);

sensor_int!(
    /// The current charge of the robot's battery in milliamp-hours (mAh)
    ///
    /// The charge value decreases as the battery is depleted during running or increases when the
    /// battery is charging.
    BatteryCharge,
    BatteryCharge,
    u16
);

sensor_int!(
    /// The estimated charge capacity of the robot's battery in milliamp-hours (mAh)
    BatteryCapacity,
    BatteryCapacity,
    u16
);
