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
pub struct CliffLeftData(bool);

impl SensorResponse for CliffLeftData {
    const PACKET: SensorPacket = SensorPacket::CliffLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffLeftData((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffFrontLeftData(bool);

impl SensorResponse for CliffFrontLeftData {
    const PACKET: SensorPacket = SensorPacket::CliffFrontLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffFrontLeftData((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffFrontRightData(bool);

impl SensorResponse for CliffFrontRightData {
    const PACKET: SensorPacket = SensorPacket::CliffFrontRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffFrontRightData((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffRightData(bool);

impl SensorResponse for CliffRightData {
    const PACKET: SensorPacket = SensorPacket::CliffRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffRightData((byte & 1) != 0))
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
