use crate::common::MockPort;
use create2::{Create, Day, Opcode, SevenSegmentDisplay};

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

#[test]
fn digit_leds_raw() {
    let mut create = Create::new(MockPort::default());

    let led1 = SevenSegmentDisplay::blank();
    let led2 = SevenSegmentDisplay::from_digit(5).expect("Valid digit");
    let led3 = SevenSegmentDisplay::new(true, true, false, true, true, false, true);
    let led4 = SevenSegmentDisplay::blank();

    create.digit_leds_raw(&[led1, led2, led3, led4]).unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::DigitLEDsRaw as u8, 0, 109, 121, 0]
    );
}

#[test]
fn digit_leds_ascii() {
    let mut create = Create::new(MockPort::default());

    create.digit_leds_ascii(&['A', 'B', 'C', 'D']).unwrap();

    assert_eq!(
        create.port().to_robot,
        &[Opcode::DigitLEDsASCII as u8, 65, 66, 67, 68]
    );
}
