pub mod cliff;

use super::{Error, SensorPacket, SensorResponse};
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BumpsAndWheelDropsData {
    pub wheel_drop_left: bool,
    pub wheel_drop_right: bool,
    pub bump_left: bool,
    pub bump_right: bool,
}

impl SensorResponse for BumpsAndWheelDropsData {
    const PACKET: SensorPacket = SensorPacket::BumpsAndWheelDrops;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(BumpsAndWheelDropsData {
            wheel_drop_left: (byte & (1 << 3)) != 0,
            wheel_drop_right: (byte & (1 << 2)) != 0,
            bump_left: (byte & (1 << 1)) != 0,
            bump_right: (byte & 1) != 0,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallData(bool);

impl SensorResponse for WallData {
    const PACKET: SensorPacket = SensorPacket::Wall;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(WallData((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualWallData(pub bool);

impl SensorResponse for VirtualWallData {
    const PACKET: SensorPacket = SensorPacket::VirtualWall;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(VirtualWallData((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WheelOvercurrentsData {
    pub left_wheel: bool,
    pub right_wheel: bool,
    pub main_brush: bool,
    pub side_brush: bool,
}

impl SensorResponse for WheelOvercurrentsData {
    const PACKET: SensorPacket = SensorPacket::WheelOvercurrents;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(WheelOvercurrentsData {
            left_wheel: (byte & (1 << 4)) != 0,
            right_wheel: (byte & (1 << 3)) != 0,
            main_brush: (byte & (1 << 2)) != 0,
            side_brush: (byte & 1) != 0,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirtDetectData(pub u8);

impl SensorResponse for DirtDetectData {
    const PACKET: SensorPacket = SensorPacket::DirtDetect;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(DirtDetectData(data[0]))
    }
}
