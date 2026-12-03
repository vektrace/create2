pub mod data;

use crate::{Create, Error, Opcode, Result};
use std::{
    io::{Read, Write},
    time,
};

const SENSOR_INTERVAL: time::Duration = time::Duration::from_millis(15);

impl<T: Write + Read> Create<T> {
    /// Requests the OI to send a packet of sensor data.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    pub fn get_sensor<U: SensorResponse>(&mut self) -> Result<U> {
        if let Some(last) = self.last_sensor_request {
            let elapsed = last.elapsed();

            if elapsed < SENSOR_INTERVAL {
                return Err(Error::SensorRateLimit {
                    remaining: SENSOR_INTERVAL - elapsed,
                });
            }
        }

        self.send(&[Opcode::Sensors as u8, U::PACKET as u8])?;

        self.last_sensor_request = Some(time::Instant::now());

        let mut response = vec![0; U::DATA_BYTES];
        self.read(response.as_mut_slice())?;

        U::decode(&response)
    }

    /// Requests the OI to send a list of sensor data.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    pub fn get_sensors(
        &mut self,
        sensors: &[SensorRequest],
    ) -> Result<Vec<Box<dyn std::any::Any>>> {
        if let Some(last) = self.last_sensor_request {
            let elapsed = last.elapsed();

            if elapsed < SENSOR_INTERVAL {
                return Err(Error::SensorRateLimit {
                    remaining: SENSOR_INTERVAL - elapsed,
                });
            }
        }

        let mut request = vec![Opcode::QueryList as u8, sensors.len() as u8];

        for sensor in sensors {
            request.push(sensor.packet as u8);
        }

        self.send(&request)?;

        self.last_sensor_request = Some(time::Instant::now());

        let total_bytes: usize = sensors.iter().map(|s| s.data_bytes).sum();

        let mut response = vec![0; total_bytes];
        self.read(&mut response)?;

        let mut results = Vec::with_capacity(sensors.len());
        let mut offset = 0;

        for sensor in sensors {
            let end = offset + sensor.data_bytes;

            results.push((sensor.decode)(&response[offset..end])?);

            offset = end;
        }

        Ok(results)
    }

    /// Stops or restarts the stream without clearing the list of requested packets.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If pause is true, the stream gets stopped without clearing the list of requested packets. If
    /// pause is false, the stream starts using the list of packets last requested.
    pub fn pause_stream(&mut self, pause: bool) -> Result<()> {
        self.send(&[Opcode::PauseResumeStream as u8, !pause as u8])
    }
}

/// iRobot Create 2 Sensor Packages according to the [Create 2 Open Interface Spec](https://cdn-shop.adafruit.com/datasheets/create_2_Open_Interface_Spec.pdf)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SensorPacket {
    /// Contains packets: 7 - 26
    ObstacleDetection = 0,
    /// Contains packets: 7 - 16
    BasicSensors = 1,
    /// Contains packets: 17 - 20
    InfraredAndMotion = 2,
    /// Contains packets: 21 - 26
    Battery = 3,
    /// Contains packets: 27 - 34
    EnvironmentalSignals = 4,
    /// Contains packets: 35 - 42
    RobotConfiguration = 5,
    /// Contains packets: 7 - 42
    CoreSensors = 6,
    /// Contains all packets
    AllSensors = 100,
    /// Contains packets: 43 - 58
    OdometryAndLightBumper = 101,
    /// Contains packets: 46 - 51
    LightBumperSignals = 106,
    /// Contains packets: 54 - 58
    MotorDiagnostics = 107,
    BumpsAndWheelDrops = 7,
    Wall = 8,
    CliffLeft = 9,
    CliffFrontLeft = 10,
    CliffFrontRight = 11,
    CliffRight = 12,
    VirtualWall = 13,
    WheelOvercurrents = 14,
    DirtDetect = 15,
    UnusedByte = 16,
    InfraredCharacterOmni = 17,
    InfraredCharacterLeft = 52,
    InfraredCharacterRight = 53,
    Buttons = 18,
    Distance = 19,
    Angle = 20,
    ChargingState = 21,
    Voltage = 22,
    Current = 23,
    Temperature = 24,
    BatteryCharge = 25,
    BatteryCapacity = 26,
    WallSignal = 27,
    CliffLeftSignal = 28,
    CliffFrontLeftSignal = 29,
    CliffFrontRightSignal = 30,
    CliffRightSignal = 31,
    // Unused = 32 & 33
    ChargingSourcesAvailable = 34,
    OIMode = 35,
    SongNumber = 36,
    SongPlaying = 37,
    NumberOfStreamPackets = 38,
    RequestedVelocity = 39,
    RequestedRadius = 40,
    RequestedRightVelocity = 41,
    RequestedLeftVelocity = 42,
    LeftEncoderCounts = 43,
    RightEncoderCounts = 44,
    LightBumper = 45,
    LightBumpLeftSignal = 46,
    LightBumpFrontLeftSignal = 47,
    LightBumpCenterLeftSignal = 48,
    LightBumpCenterRightSignal = 49,
    LightBumpFrontRightSignal = 50,
    LightBumpRightSignal = 51,
    LeftMotorCurrent = 54,
    RightMotorCurrent = 55,
    MainBrushMotorCurrent = 56,
    SideBrushMotorCurrent = 57,
    Stasis = 58,
}

/// A request for a specific sensor packet
pub struct SensorRequest {
    packet: SensorPacket,
    data_bytes: usize,
    decode: fn(&[u8]) -> Result<Box<dyn std::any::Any>>,
}

impl SensorRequest {
    /// Creates a new sensor request for the specified [`SensorResponse`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use create2::sensor::{SensorRequest, data::BumpsAndWheelDropsData};
    /// let request = SensorRequest::of::<BumpsAndWheelDropsData>();
    /// ```
    pub fn of<T: SensorResponse + 'static>() -> Self {
        Self {
            packet: T::PACKET,
            data_bytes: T::DATA_BYTES,
            decode: |data| Ok(Box::new(T::decode(data)?)),
        }
    }
}

pub trait SensorResponse: Sized {
    const PACKET: SensorPacket;
    const DATA_BYTES: usize;

    fn decode(data: &[u8]) -> Result<Self>;
}
