use crate::common::MockPort;
use create2::{
    Create, Opcode,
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

    let bumper_request = SensorRequest::of::<BumpsAndWheelDropsData>();
    let virtual_wall_request = SensorRequest::of::<VirtualWallData>();
    let data = create
        .get_sensors(&[bumper_request, virtual_wall_request])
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
fn pause_stream() {
    let mut create = Create::new(MockPort::default());

    create.pause_stream(true).unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::PauseResumeStream as u8, 0]
    );
}
