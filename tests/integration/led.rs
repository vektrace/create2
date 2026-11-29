use crate::common::MockPort;
use create2::{Create, Opcode};

#[test]
fn leds() {
    let mut create = Create::new(MockPort::default());

    create.leds(false, true, false, false, 0, 128).unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::LEDs as u8, 4, 0, 128]);
}
