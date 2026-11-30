use crate::common::MockPort;
use create2::{Create, Day, Opcode};

#[test]
fn leds() {
    let mut create = Create::new(MockPort::default());

    create.leds(false, true, false, false, 0, 128).unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::LEDs as u8, 4, 0, 128]);
}

#[test]
fn scheduling_leds() {
    let mut create = Create::new(MockPort::default());

    create
        .scheduling_leds(
            &[Day::Sunday, Day::Wednesday],
            true,
            false,
            true,
            false,
            false,
        )
        .unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::SchedulingLEDs as u8, 9, 20]
    );
}
