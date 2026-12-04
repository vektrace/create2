use crate::common::MockPort;
use create2::{
    Create, Error, Opcode,
    sensor::{data::*, *},
};

#[test]
fn sensor_timeout() {
    let mut create = Create::new(MockPort {
        from_robot: vec![10],
        ..Default::default()
    });

    assert!(create.get_sensor::<BumpsAndWheelDropsData>().is_ok());
    assert!(create.get_sensor::<BumpsAndWheelDropsData>().is_err());
}

#[test]
fn get_sensor() {
    // TODO: request all sensor readings (Full group)
    let mut create = Create::new(MockPort {
        from_robot: vec![10],
        ..Default::default()
    });

    let sensor_data: BumpsAndWheelDropsData = create.get_sensor().unwrap();

    assert_eq!(
        create.port().to_robot,
        &[
            Opcode::Sensors as u8,
            SensorPacket::BumpsAndWheelDrops as u8
        ]
    );
    assert_eq!(
        sensor_data,
        BumpsAndWheelDropsData {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
}

#[test]
fn get_sensors() {
    let mut create = Create::new(MockPort {
        from_robot: vec![10, 1],
        ..Default::default()
    });

    let data = create
        .get_sensors(&[
            SensorRequest::of::<BumpsAndWheelDropsData>(),
            SensorRequest::of::<VirtualWallData>(),
        ])
        .unwrap();

    let bumper_data = data[0].downcast_ref::<BumpsAndWheelDropsData>().unwrap();
    let virtual_wall_data = data[1].downcast_ref::<VirtualWallData>().unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::QueryList as u8, 2, 7, 13]);
    assert_eq!(
        *bumper_data,
        BumpsAndWheelDropsData {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
    assert_eq!(*virtual_wall_data, VirtualWallData(true))
}

#[test]
fn stream() {
    let checksum = (256 - (19 + 4 + 7 + 10 + 13 + 1)) as u8;
    let mut create = Create::new(MockPort {
        from_robot: vec![19, 4, 7, 10, 13, 1, checksum],
        ..Default::default()
    });

    let mut stream = create
        .stream(&[
            SensorRequest::of::<BumpsAndWheelDropsData>(),
            SensorRequest::of::<VirtualWallData>(),
        ])
        .unwrap();

    let data = stream.next().unwrap().unwrap();

    let (_, bumper_data) = data
        .iter()
        .find(|(p, _)| *p == SensorPacket::BumpsAndWheelDrops)
        .unwrap();
    let bumper_data = bumper_data
        .downcast_ref::<BumpsAndWheelDropsData>()
        .unwrap();

    let (_, virtual_wall_data) = data
        .iter()
        .find(|(p, _)| *p == SensorPacket::VirtualWall)
        .unwrap();

    let virtual_wall_data = virtual_wall_data.downcast_ref::<VirtualWallData>().unwrap();

    assert!(if let Some(Err(err)) = stream.next()
        && let Error::Io(io_err) = err
    {
        matches!(io_err.kind(), std::io::ErrorKind::WouldBlock)
    } else {
        false
    });

    // stop sends request for empty QueryList
    stream.stop().unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::Stream as u8, 2, 7, 13, Opcode::QueryList as u8, 0]
    );
    assert_eq!(
        *bumper_data,
        BumpsAndWheelDropsData {
            wheel_drop_left: true,
            wheel_drop_right: false,
            bump_left: true,
            bump_right: false
        }
    );
    assert_eq!(*virtual_wall_data, VirtualWallData(true));
}

#[test]
fn pause_stream() {
    let mut create = Create::new(MockPort::default());

    create.pause_stream(true).unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::PauseResumeStream as u8, 0]
    );
}
