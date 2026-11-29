use crate::{Create, Opcode, Result};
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
}
