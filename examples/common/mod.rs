use anyhow::{Result, bail};
use create2::Create;
use dialoguer::{Select, theme::ColorfulTheme};
use serialport::{SerialPortInfo, SerialPortType};
use std::io::{Read, Write};
use std::ops::{Deref, DerefMut};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

pub struct StopGuard<T: Read + Write> {
    create: Create<T>,
    running: Arc<AtomicBool>,
}

impl<T: Read + Write> StopGuard<T> {
    pub fn running(&self) -> Arc<AtomicBool> {
        self.running.clone()
    }
}

impl<T: Read + Write> Deref for StopGuard<T> {
    type Target = Create<T>;
    fn deref(&self) -> &Self::Target {
        &self.create
    }
}

impl<T: Read + Write> DerefMut for StopGuard<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.create
    }
}

pub fn open_port() -> Result<StopGuard<Box<dyn serialport::SerialPort>>> {
    let ports = serialport::available_ports()?;

    if ports.is_empty() {
        bail!("no serial ports found");
    }

    let index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Please select the serial port a Create 2 robot is connected to")
        .items(ports.iter().map(serial_port_info).collect::<Vec<_>>())
        .interact()?;

    let port = serialport::new(&ports[index].port_name, 115200)
        .timeout(Duration::from_millis(500))
        .open()?;

    let running = Arc::new(AtomicBool::new(true));
    ctrlc::set_handler({
        let running = running.clone();
        move || running.store(false, Ordering::Relaxed)
    })?;
    Ok(StopGuard {
        create: Create::new(port),
        running,
    })
}

pub fn serial_port_info(port: &SerialPortInfo) -> String {
    match &port.port_type {
        SerialPortType::UsbPort(usb) => {
            format!("{} ({:04x}:{:04x})", port.port_name, usb.vid, usb.pid)
        }
        SerialPortType::PciPort => {
            format!("{} (PCI)", port.port_name)
        }
        SerialPortType::BluetoothPort => {
            format!("{} (Bluetooth)", port.port_name)
        }
        _ => port.port_name.clone(),
    }
}
