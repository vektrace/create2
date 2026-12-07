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
pub mod infrared_character;
pub mod light_bumper;
pub mod motor_current;
pub mod requested;
pub mod song;

use super::{Error, SensorPacket, SensorResponse};
use crate::{OperatingMode, Result};

sensor_bits!(
    /// TODO:
    BumpsAndWheelDrops,
    BumpsAndWheelDrops {
        wheel_drop_left: 3,
        wheel_drop_right: 2,
        bump_left: 1,
        bump_right: 0,
    }
);

sensor_bool!(
    /// TODO:
    Wall,
    Wall
);

sensor_bool!(
    /// TODO:
    VirtualWall,
    VirtualWall
);

sensor_bits!(
    /// TODO:
    WheelOvercurrents,
    WheelOvercurrents {
        left_wheel: 4,
        right_wheel: 3,
        main_brush: 2,
        side_brush: 0,
    }
);

sensor_int!(
    /// TODO:
    DirtDetect,
    DirtDetect,
    u8
);

sensor_bits!(
    /// TODO:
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
    /// TODO:
    Distance,
    Distance,
    i16
);

sensor_int!(
    /// TODO:
    Angle,
    Angle,
    i16
);

sensor_int!(
    /// TODO:
    WallSignal,
    WallSignal,
    u16
);

sensor_bits!(
    /// TODO:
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
    /// TODO:
    NumberOfStreamPackets,
    NumberOfStreamPackets,
    u8
);

sensor_int!(
    /// TODO:
    LeftEncoderCounts,
    LeftEncoderCounts,
    u16
);

sensor_int!(
    /// TODO:
    RightEncoderCounts,
    RightEncoderCounts,
    u16
);

sensor_bool!(
    /// TODO:
    Stasis,
    Stasis
);
