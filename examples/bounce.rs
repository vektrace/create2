//! Drives the Create 2 forward until it bumps into something, then backs up, turns away from the
//! side which got hit and continues. Runs until interrupted with Ctrl-C.
//!
//! ## Running
//! ```
//! cargo run --example bounce
//! ```
//!
//! You will be asked to pick the serial port of a powered-on robot.

mod common;

use anyhow::Result;
use common::open_port;
use create2::{OperatingMode, Radius, sensor::data::group::ObstacleDetection};
use std::time::Duration;

fn main() -> Result<()> {
    let mut create = open_port()?;
    let running = create.running();

    create.start()?;
    create.set_mode(OperatingMode::Safe)?;
    std::thread::sleep(Duration::from_millis(500));

    while running.load(std::sync::atomic::Ordering::Relaxed) {
        let sensors = create.get_sensor::<ObstacleDetection>()?;

        let hit = sensors.bumps_and_wheel_drops.bump_left
            || sensors.bumps_and_wheel_drops.bump_right
            || sensors.virtual_wall.0
            || sensors.cliff_left.0
            || sensors.cliff_front_left.0
            || sensors.cliff_front_right.0
            || sensors.cliff_right.0;

        if hit {
            // stop
            create.drive(0, Radius::Straight)?;

            // back up a bit
            create.drive(-150, Radius::Straight)?;
            std::thread::sleep(Duration::from_millis(400));
            // pick direction
            let spin = if sensors.bumps_and_wheel_drops.bump_left {
                Radius::SpinClockwise
            } else {
                Radius::SpinCounterClockwise
            };
            create.drive(150, spin)?;
            std::thread::sleep(Duration::from_millis(650));
        }

        create.drive(200, Radius::Straight)?;
        std::thread::sleep(Duration::from_millis(30));
    }

    create.drive(0, Radius::Straight)?;
    create.stop()?;

    Ok(())
}
