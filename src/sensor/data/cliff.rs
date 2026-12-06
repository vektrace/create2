use super::{Error, Result, SensorPacket, SensorResponse};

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
