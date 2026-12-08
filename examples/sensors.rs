//! Periodically prints Create 2 sensor readings. Runs until interrupted with Ctrl-C.
//!
//! ## Running
//! ```
//! cargo run --example sensors
//! ```
//!
//! You will be asked to pick the serial port of a powered-on robot.

mod common;

use anyhow::Result;
use common::open_port;
use create2::sensor::{SensorPacket, SensorRequest, data::group::BasicSensors};
use std::time::Duration;

fn main() -> Result<()> {
    let mut create = open_port()?;
    let running = create.running();

    create.start()?;
    std::thread::sleep(Duration::from_millis(500));

    while running.load(std::sync::atomic::Ordering::Relaxed) {
        let sensors = create.get_sensor::<BasicSensors>()?;

        println!("Bump right? {}", sensors.bumps_and_wheel_drops.bump_right);
        println!("Bump left? {}", sensors.bumps_and_wheel_drops.bump_left);
        println!();
        println!("=== Buttons pressed ===");
        println!("Clock: {}", sensors.buttons.clock);
        println!("Schedule: {}", sensors.buttons.schedule);
        println!("Day: {}", sensors.buttons.day);
        println!("Hour: {}", sensors.buttons.hour);
        println!("Minute: {}", sensors.buttons.minute);
        println!("Dock: {}", sensors.buttons.dock);
        println!("Spot: {}", sensors.buttons.spot);
        println!("Clean: {}", sensors.buttons.clean);
        println!();
        println!("Distance: {}", sensors.distance.0);
        println!("Angle: {}", sensors.angle.0);
        println!("Voltage: {}", sensors.voltage.0);
        println!("Current: {}", sensors.current.0);
        println!("Temperature: {}", sensors.temperature.0);

        std::thread::sleep(Duration::from_secs(1));
    }

    create.stop()?;

    Ok(())
}
