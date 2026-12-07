pub mod data;

use crate::{Create, Error, Opcode, Result};
use std::{
    io::{Read, Write},
    time,
};

const SENSOR_INTERVAL: time::Duration = time::Duration::from_millis(15);

impl<T: Write + Read> Create<T> {
    fn check_sensor_rate_limit(&self) -> Result<()> {
        if let Some(last) = self.last_sensor_request {
            let elapsed = last.elapsed();

            if elapsed < SENSOR_INTERVAL {
                return Err(Error::SensorRateLimit {
                    remaining: SENSOR_INTERVAL.saturating_sub(elapsed),
                });
            }
        }

        Ok(())
    }
    /// Requests the OI to send a packet of sensor data.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    pub fn get_sensor<U: SensorResponse>(&mut self) -> Result<U> {
        self.check_sensor_rate_limit()?;

        self.send(&[Opcode::Sensors as u8, U::PACKET as u8])?;

        self.last_sensor_request = Some(time::Instant::now());

        let mut response = vec![0; U::DATA_BYTES];
        self.read(response.as_mut_slice())?;

        U::decode(&response)
    }

    /// Requests the OI to send a list of sensor data.
    ///
    /// Sensor data is returned in the same order as requested.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    pub fn get_sensors(
        &mut self,
        sensors: &[SensorRequest],
    ) -> Result<Vec<Box<dyn std::any::Any>>> {
        self.check_sensor_rate_limit()?;

        let mut request = vec![
            Opcode::QueryList as u8,
            u8::try_from(sensors.len()).map_err(|_| Error::TooManySensorsRequested {
                count: sensors.len(),
            })?,
        ];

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

    /// Starts a stream of data packets.
    ///
    /// The list of packets requested is sent every 15ms.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    pub fn stream(&mut self, sensors: &[SensorRequest]) -> Result<SensorStream<'_, T>> {
        let mut request = vec![
            Opcode::Stream as u8,
            u8::try_from(sensors.len()).map_err(|_| Error::TooManySensorsRequested {
                count: sensors.len(),
            })?,
        ];

        for sensor in sensors {
            request.push(sensor.packet as u8);
        }

        self.send(&request)?;

        Ok(SensorStream::new(self.port_mut(), sensors.to_vec()))
    }

    /// Stops or restarts the stream without clearing the list of requested packets.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If pause is true, the stream gets stopped without clearing the list of requested packets. If
    /// pause is false, the stream starts using the list of packets last requested.
    pub fn pause_stream(&mut self, pause: bool) -> Result<()> {
        self.send(&[Opcode::PauseResumeStream as u8, u8::from(!pause)])
    }
}

u8_enum!(
    /// iRobot Create 2 Sensor Packages according to the [Create 2 Open Interface Spec](https://cdn-shop.adafruit.com/datasheets/create_2_Open_Interface_Spec.pdf)
    SensorPacket {
        /// Contains packets: 7 - 26
        BasicSensors: 0,
        /// Contains packets: 7 - 16
        ObstacleDetection: 1,
        /// Contains packets: 17 - 20
        InfraredAndMotion: 2,
        /// Contains packets: 21 - 26
        Battery: 3,
        /// Contains packets: 27 - 34
        EnvironmentalSignals: 4,
        /// Contains packets: 35 - 42
        RobotConfiguration: 5,
        /// Contains packets: 7 - 42
        CoreSensors: 6,
        /// Contains all packets
        AllSensors: 100,
        /// Contains packets: 43 - 58
        OdometryAndLightBumper: 101,
        /// Contains packets: 46 - 51
        LightBumperSignals: 106,
        /// Contains packets: 54 - 58
        MotorDiagnostics: 107,
        BumpsAndWheelDrops: 7,
        Wall: 8,
        CliffLeft: 9,
        CliffFrontLeft: 10,
        CliffFrontRight: 11,
        CliffRight: 12,
        VirtualWall: 13,
        WheelOvercurrents: 14,
        DirtDetect: 15,
        // UnusedByte = 16
        InfraredCharacterOmni: 17,
        InfraredCharacterLeft: 52,
        InfraredCharacterRight: 53,
        Buttons: 18,
        Distance: 19,
        Angle: 20,
        ChargingState: 21,
        Voltage: 22,
        Current: 23,
        Temperature: 24,
        BatteryCharge: 25,
        BatteryCapacity: 26,
        WallSignal: 27,
        CliffLeftSignal: 28,
        CliffFrontLeftSignal: 29,
        CliffFrontRightSignal: 30,
        CliffRightSignal: 31,
        // Unused = 32 & 33
        ChargingSourcesAvailable: 34,
        OIMode: 35,
        SongNumber: 36,
        SongPlaying: 37,
        NumberOfStreamPackets: 38,
        RequestedVelocity: 39,
        RequestedRadius: 40,
        RequestedRightVelocity: 41,
        RequestedLeftVelocity: 42,
        LeftEncoderCounts: 43,
        RightEncoderCounts: 44,
        LightBumper: 45,
        LightBumpLeftSignal: 46,
        LightBumpFrontLeftSignal: 47,
        LightBumpCenterLeftSignal: 48,
        LightBumpCenterRightSignal: 49,
        LightBumpFrontRightSignal: 50,
        LightBumpRightSignal: 51,
        LeftMotorCurrent: 54,
        RightMotorCurrent: 55,
        MainBrushMotorCurrent: 56,
        SideBrushMotorCurrent: 57,
        Stasis: 58,
    }
);

/// A request for a specific sensor packet
#[derive(Debug, Clone)]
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
    /// # use create2::sensor::{SensorRequest, data::BumpsAndWheelDrops};
    /// let request = SensorRequest::of::<BumpsAndWheelDrops>();
    /// ```
    #[must_use]
    pub fn of<T: SensorResponse + 'static>() -> Self {
        Self {
            packet: T::PACKET,
            data_bytes: T::DATA_BYTES,
            decode: |data| Ok(Box::new(T::decode(data)?)),
        }
    }

    /// The sensor packet this request refers to.
    #[must_use]
    pub fn packet(&self) -> SensorPacket {
        self.packet
    }
}

pub trait SensorResponse: Sized {
    const PACKET: SensorPacket;
    const DATA_BYTES: usize;

    fn decode(data: &[u8]) -> Result<Self>;
}

/// A stream of sensor data
///
/// Should block while waiting for sensor data, however, it might return
/// a [`ErrorKind::WouldBlock`](std::io::ErrorKind::WouldBlock) error.
pub struct SensorStream<'a, T: Write + Read> {
    port: &'a mut T,
    sensors: Vec<SensorRequest>,
    data_bytes: usize,
    done: bool,
}

impl<'a, T: Write + Read> SensorStream<'a, T> {
    pub(crate) fn new(port: &'a mut T, sensors: Vec<SensorRequest>) -> Self {
        let data_bytes = sensors.iter().map(|s| s.data_bytes).sum();

        Self {
            port,
            sensors,
            data_bytes,
            done: false,
        }
    }
}

impl<T: Write + Read> SensorStream<'_, T> {
    /// Stops or restarts the stream without clearing the list of requested packets.
    ///
    /// Available in modes: [`Passive`](crate::OperatingMode::Passive),
    /// [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// If pause is true, the stream gets stopped without clearing the list of requested packets. If
    /// pause is false, the stream starts using the list of packets last requested.
    pub fn pause(&mut self, pause: bool) -> Result<()> {
        Ok(self
            .port
            .write_all(&[Opcode::PauseResumeStream as u8, u8::from(!pause)])
            .and_then(|()| self.port.flush())?)
    }
}

impl<T: Write + Read> Iterator for SensorStream<'_, T> {
    type Item = Result<Vec<(SensorPacket, Box<dyn std::any::Any>)>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let mut buf = vec![0u8; self.data_bytes + self.sensors.len() + 3];

        if let Err(e) = self.port.read_exact(&mut buf) {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                self.done = true;
                return None;
            }
            return Some(Err(Error::Io(e)));
        }

        let (&checksum, data) = buf.split_last().expect("buf is never empty");

        let sum = data.iter().fold(0u8, |acc, b| acc.wrapping_add(*b));

        if checksum.wrapping_add(sum) != 0 {
            self.done = true;
            return Some(Err(Error::StreamChecksumMismatch {
                expected: sum,
                got: checksum,
            }));
        }

        if buf[0] != 19 {
            self.done = true;
            return Some(Err(Error::InvalidStreamHeader {
                expected: 19,
                got: buf[0],
            }));
        }

        let expected_bytes = self.data_bytes + self.sensors.len();
        if buf[1] as usize != expected_bytes {
            self.done = true;
            return Some(Err(Error::InvalidStreamLength {
                expected: expected_bytes,
                got: buf[1] as usize,
            }));
        }

        let mut results = Vec::with_capacity(self.sensors.len());
        // skip header and n-bytes
        let mut offset = 2;

        for sensor in &self.sensors {
            let sensor_packet = &data[offset];
            offset += 1;
            let end = offset + sensor.data_bytes;
            results.push((
                (*sensor_packet)
                    .try_into()
                    .expect("sensor packets coming from the create should be valid"),
                match (sensor.decode)(&data[offset..end]) {
                    Ok(v) => v,
                    Err(e) => {
                        self.done = true;
                        return Some(Err(e));
                    }
                },
            ));
            offset = end;
        }

        Some(Ok(results))
    }
}

impl<T: Write + Read> std::iter::FusedIterator for SensorStream<'_, T> {}
