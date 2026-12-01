use crate::common::MockPort;
use create2::{Button, Create, Opcode};

#[test]
fn buttons() {
    let mut create = Create::new(MockPort::default());

    create
        .buttons(&[Button::Clock, Button::Day, Button::Dock])
        .unwrap();

    assert_eq!(create.port().to_robot, &[Opcode::Buttons as u8, 164]);
}
