use super::{Error, Result, SensorPacket, SensorResponse};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliffLeft(pub bool);

impl SensorResponse for CliffLeft {
    const PACKET: SensorPacket = SensorPacket::CliffLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffLeft((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliffFrontLeft(pub bool);

impl SensorResponse for CliffFrontLeft {
    const PACKET: SensorPacket = SensorPacket::CliffFrontLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffFrontLeft((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliffFrontRight(pub bool);

impl SensorResponse for CliffFrontRight {
    const PACKET: SensorPacket = SensorPacket::CliffFrontRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffFrontRight((byte & 1) != 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliffRight(pub bool);

impl SensorResponse for CliffRight {
    const PACKET: SensorPacket = SensorPacket::CliffRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        let byte = data[0];

        Ok(CliffRight((byte & 1) != 0))
    }
}
