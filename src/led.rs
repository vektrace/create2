use crate::{Create, Day, Opcode, Result};
use std::io::{Read, Write};

impl<T: Write + Read> Create<T> {
    /// Controls the LEDs of the robot.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// Dock/Home and Spot use green LEDs, Check Robot uses an orange LED and Debris uses a blue LED.
    ///
    /// Power uses a bicolor (red/green) LED, where 0 = green and 255 = red. Intermediate values are
    /// intermediate colors (orange, yellow, etc). The intensity can also be controlled: 0 = off,
    /// 255 = full, intermediate values are intermediate intensities.
    pub fn leds(
        &mut self,
        check_robot: bool,
        dock: bool,
        spot: bool,
        debris: bool,
        power_color: u8,
        power_intensity: u8,
    ) -> Result<()> {
        let led_bits =
            ((check_robot as u8) << 3) | ((dock as u8) << 2) | ((spot as u8) << 1) | (debris as u8);

        self.send(&[Opcode::LEDs as u8, led_bits, power_color, power_intensity])
    }

    /// Controls the state of the scheduling LEDs of the robot.
    ///
    /// Available in modes: [`Safe`](crate::OperatingMode::Safe), [`Full`](crate::OperatingMode::Full)
    ///
    /// All use red LEDs.
    pub fn scheduling_leds(
        &mut self,
        weekday_led: &[Day],
        schedule: bool,
        clock: bool,
        am: bool,
        pm: bool,
        colon: bool,
    ) -> Result<()> {
        let weekday_bits = weekday_led.iter().map(|d| d.bit()).sum();
        let scheduling_bits = ((schedule as u8) << 4)
            | ((clock as u8) << 3)
            | ((am as u8) << 2)
            | ((pm as u8) << 1)
            | (colon as u8);

        self.send(&[Opcode::SchedulingLEDs as u8, weekday_bits, scheduling_bits])
    }
}
