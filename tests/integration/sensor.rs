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
}
