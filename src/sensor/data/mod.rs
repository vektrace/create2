macro_rules! sensor_bool {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub bool);

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                Ok($name((data[0] & 1) != 0))
            }
        }
    };
}

macro_rules! sensor_int {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident, $ty:ty
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub $ty);

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = std::mem::size_of::<$ty>();

            fn decode(data: &[u8]) -> Result<Self> {
                Ok($name(<$ty>::from_be_bytes(data.try_into().map_err(|_| Error::InvalidSensorData)?)))
            }
        }
    };
}

macro_rules! sensor_bits {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident { $($(#[$field_attr:meta])* $field:ident: $bit_index:literal),+ $(,)? }
    ) => {
        $(#[$attr])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            $(
                $(#[$field_attr])*
                pub $field: bool,
            )*
        }

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                let byte = data[0];

                Ok($name {
                    $(
                        $field: (byte & (1 << $bit_index)) != 0
                    ),*
                })
            }
        }
    };
}

macro_rules! sensor_enum {
    (
        $(#[$attr:meta])*
        $packet:ident, $name:ident { $($(#[$variant_attr:meta])* $variant:ident: $discriminant:literal),+ $(,)? }
    ) => {
        u8_enum!(
            $(#[$attr])*
            $name {
                $(
                    $(#[$variant_attr])*
                    $variant: $discriminant,
                )*
            }
        );

        impl SensorResponse for $name {
            const PACKET: SensorPacket = SensorPacket::$packet;
            const DATA_BYTES: usize = 1;

            fn decode(data: &[u8]) -> Result<Self> {
                if data.len() != Self::DATA_BYTES {
                    return Err(Error::InvalidSensorData);
                }

                Self::try_from(data[0]).map_err(|_| Error::InvalidSensorData)
            }
        }
    };
}

pub mod battery;
pub mod cliff;
pub mod group;
pub mod infrared_character;
pub mod light_bumper;
pub mod motor_current;
pub mod requested;
pub mod song;

use super::{Error, SensorPacket, SensorResponse};
use crate::{OperatingMode, Result};

sensor_bits!(
    /// The state of the bumper and wheel drop sensors
    BumpsAndWheelDrops,
    BumpsAndWheelDrops {
        wheel_drop_left: 3,
        wheel_drop_right: 2,
        bump_left: 1,
        bump_right: 0,
    }
);

sensor_bool!(
    /// The state of the wall sensor
    Wall,
    Wall
);

sensor_bool!(
    /// The state of the virtual wall detector
    VirtualWall,
    VirtualWall
);

sensor_bits!(
    /// The state of the four wheel overcurrent sensors
    ///
    /// There is no overcurrent sensor for the vacuum
    WheelOvercurrents,
    WheelOvercurrents {
        left_wheel: 4,
        right_wheel: 3,
        main_brush: 2,
        side_brush: 0,
    }
);

sensor_int!(
    /// The level of the dirt detect sensor
    DirtDetect,
    DirtDetect,
    u8
);

sensor_bits!(
    /// The state of the buttons
    ///
    /// Buttons which don't exist on some models will always return false on those models.
    Buttons,
    Buttons {
        clock: 7,
        schedule: 6,
        day: 5,
        hour: 4,
        minute: 3,
        dock: 2,
        spot: 1,
        clean: 0,
    }
);

sensor_int!(
    /// The distance the robot has travelled in millimeters since it was last requested
    ///
    /// This is the same as the sum of distance travelled by both wheels divided by two.
    ///
    /// The value is capped at its minimum or maximum if it is not polled frequently enough.
    Distance,
    Distance,
    i16
);

sensor_int!(
    /// The angle in degrees the robot has turned since it was last requested
    ///
    /// Counter-clockwise angles are positive, clockwise angles are negative.
    ///
    /// The value is capped at its minimum or maximum if it is not polled frequently enough.
    Angle,
    Angle,
    i16
);

sensor_int!(
    /// The strength of the wall signal
    WallSignal,
    WallSignal,
    u16
);

sensor_bits!(
    /// The robot's connection to the Home Base and Internal Charger
    ChargingSourcesAvailable,
    ChargingSourcesAvailable {
        home_base: 1,
        internal_charger: 0,
    }
);

impl SensorResponse for OperatingMode {
    const PACKET: SensorPacket = SensorPacket::OIMode;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        match data[0] {
            0 => Ok(OperatingMode::Off),
            1 => Ok(OperatingMode::Passive),
            2 => Ok(OperatingMode::Safe),
            3 => Ok(OperatingMode::Full),
            _ => Err(Error::InvalidSensorData),
        }
    }
}

sensor_int!(
    /// The number of data stream packets
    NumberOfStreamPackets,
    NumberOfStreamPackets,
    u8
);

sensor_int!(
    /// The cumulative number of raw left encoder counts
    LeftEncoderCounts,
    LeftEncoderCounts,
    u16
);

sensor_int!(
    /// The cumulative number of raw right encoder counts
    RightEncoderCounts,
    RightEncoderCounts,
    u16
);

sensor_bool!(
    /// Whether the robot is making forward progress or not
    ///
    /// Only true if the robot is driving forward, false when the robot is turning, driving backward
    /// or not driving at all.
    Stasis,
    Stasis
);
