use super::{Error, Result, SensorPacket, SensorResponse};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfraredCharacterOmni(pub u8);

impl SensorResponse for InfraredCharacterOmni {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterOmni;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(InfraredCharacterOmni(data[0]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfraredCharacterLeft(pub u8);

impl SensorResponse for InfraredCharacterLeft {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterLeft;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(InfraredCharacterLeft(data[0]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfraredCharacterRight(pub u8);

impl SensorResponse for InfraredCharacterRight {
    const PACKET: SensorPacket = SensorPacket::InfraredCharacterRight;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(InfraredCharacterRight(data[0]))
    }
}
