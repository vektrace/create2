pub mod battery;
pub mod cliff;
pub mod infrared_character;

use super::{Error, SensorPacket, SensorResponse};
use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BumpsAndWheelDrops {
    pub wheel_drop_left: bool,
    pub wheel_drop_right: bool,
    pub bump_left: bool,
    pub bump_right: bool,
}

impl SensorResponse for BumpsAndWheelDrops {
    const PACKET: SensorPacket = SensorPacket::BumpsAndWheelDrops;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(BumpsAndWheelDrops {
            wheel_drop_left: (byte & (1 << 3)) != 0,
            wheel_drop_right: (byte & (1 << 2)) != 0,
            bump_left: (byte & (1 << 1)) != 0,
            bump_right: (byte & 1) != 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wall(pub bool);

impl SensorResponse for Wall {
    const PACKET: SensorPacket = SensorPacket::Wall;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(Wall((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualWall(pub bool);

impl SensorResponse for VirtualWall {
    const PACKET: SensorPacket = SensorPacket::VirtualWall;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(VirtualWall((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WheelOvercurrents {
    pub left_wheel: bool,
    pub right_wheel: bool,
    pub main_brush: bool,
    pub side_brush: bool,
}

impl SensorResponse for WheelOvercurrents {
    const PACKET: SensorPacket = SensorPacket::WheelOvercurrents;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(WheelOvercurrents {
            left_wheel: (byte & (1 << 4)) != 0,
            right_wheel: (byte & (1 << 3)) != 0,
            main_brush: (byte & (1 << 2)) != 0,
            side_brush: (byte & 1) != 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirtDetect(pub u8);

impl SensorResponse for DirtDetect {
    const PACKET: SensorPacket = SensorPacket::DirtDetect;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(DirtDetect(data[0]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Buttons {
    pub clock: bool,
    pub schedule: bool,
    pub day: bool,
    pub hour: bool,
    pub minute: bool,
    pub dock: bool,
    pub spot: bool,
    pub clean: bool,
}

impl SensorResponse for Buttons {
    const PACKET: SensorPacket = SensorPacket::Buttons;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(Buttons {
            clock: (byte & (1 << 7)) != 0,
            schedule: (byte & (1 << 6)) != 0,
            day: (byte & (1 << 5)) != 0,
            hour: (byte & (1 << 4)) != 0,
            minute: (byte & (1 << 3)) != 0,
            dock: (byte & (1 << 2)) != 0,
            spot: (byte & (1 << 1)) != 0,
            clean: (byte & 1) != 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distance(pub i16);

impl SensorResponse for Distance {
    const PACKET: SensorPacket = SensorPacket::Distance;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Distance(i16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Angle(pub i16);

impl SensorResponse for Angle {
    const PACKET: SensorPacket = SensorPacket::Angle;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Angle(i16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}
