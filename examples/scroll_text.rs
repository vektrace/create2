//! Uses the seven segment displays on the Create 2 to scroll any text of any length. Runs until
//! interrupted with Ctrl-C.
//!
//! ## Running
//! ```
//! cargo run --example scroll_text
//! ```
//!
//! You will be asked to pick the serial port of a powered-on robot.

mod common;

use anyhow::Result;
use common::open_port;
use create2::OperatingMode;
use std::time::Duration;

fn main() -> Result<()> {
    let mut create = open_port()?;
    let running = create.running();

    create.start()?;
    create.set_mode(OperatingMode::Safe)?;
    std::thread::sleep(Duration::from_millis(500));

    let letters = ['C', 'R', 'E', 'A', 'T', 'E', ' ', '2', ' '];
    let mut offset = 0;

    while running.load(std::sync::atomic::Ordering::Relaxed) {
        let mut frame = [' '; 4];
        for (i, c) in frame.iter_mut().enumerate() {
            *c = letters[(offset + i) % letters.len()];
        }

        create.digit_leds_ascii(&frame)?;
        offset = (offset + 1) % letters.len();

        std::thread::sleep(Duration::from_millis(250));
    }

    create.stop()?;

    Ok(())
}
