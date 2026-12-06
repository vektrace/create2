use super::{Error, Result, SensorPacket, SensorResponse};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ChargingState {
    NotCharging = 0,
    ReconditioningCharging = 1,
    FullCharging = 2,
    TrickleCharging = 3,
    Waiting = 4,
    ChargingFaultCondition = 5,
}

impl TryFrom<u8> for ChargingState {
    type Error = ();

    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(ChargingState::NotCharging),
            1 => Ok(ChargingState::ReconditioningCharging),
            2 => Ok(ChargingState::FullCharging),
            3 => Ok(ChargingState::TrickleCharging),
            4 => Ok(ChargingState::Waiting),
            5 => Ok(ChargingState::ChargingFaultCondition),
            _ => Err(()),
        }
    }
}

impl SensorResponse for ChargingState {
    const PACKET: SensorPacket = SensorPacket::ChargingState;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        data[0].try_into().map_err(|_| Error::InvalidSensorData)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voltage(pub u16);

impl SensorResponse for Voltage {
    const PACKET: SensorPacket = SensorPacket::Voltage;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Voltage(u16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Current(pub i16);

impl SensorResponse for Current {
    const PACKET: SensorPacket = SensorPacket::Current;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Current(i16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Temperature(pub i8);

impl SensorResponse for Temperature {
    const PACKET: SensorPacket = SensorPacket::Temperature;
    const DATA_BYTES: usize = 1;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(Temperature(data[0] as i8))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryCharge(pub u16);

impl SensorResponse for BatteryCharge {
    const PACKET: SensorPacket = SensorPacket::BatteryCharge;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(BatteryCharge(u16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryCapacity(pub u16);

impl SensorResponse for BatteryCapacity {
    const PACKET: SensorPacket = SensorPacket::BatteryCapacity;
    const DATA_BYTES: usize = 2;

    fn decode(data: &[u8]) -> Result<Self> {
        if data.len() != Self::DATA_BYTES {
            return Err(Error::InvalidSensorData);
        }

        Ok(BatteryCapacity(u16::from_be_bytes(
            data.try_into()
                .expect("data is guaranteed to be the correct length"),
        )))
    }
}
