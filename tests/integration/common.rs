use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{Error as IoError, ErrorKind, Read, Result, Write};
use std::rc::Rc;

/// Adds bytes while the port is owned or borrowed
#[derive(Debug, Clone)]
pub struct Feeder(Rc<RefCell<VecDeque<u8>>>);

impl Feeder {
    pub fn send(&self, bytes: &[u8]) {
        self.0.borrow_mut().extend(bytes);
    }
}

#[derive(Debug, Default)]
pub struct MockPort {
    /// Data sent to the robot
    pub to_robot: Vec<u8>,
    /// Data received from the robot
    pub from_robot: Vec<u8>,
    /// Port always fails with the set error
    pub fail: Option<ErrorKind>,
    shared: Rc<RefCell<VecDeque<u8>>>,
}

impl MockPort {
    pub fn feeder(&self) -> Feeder {
        Feeder(self.shared.clone())
    }
}

impl Write for MockPort {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        if let Some(err) = self.fail {
            return Err(err.into());
        }

        self.to_robot.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<()> {
        if let Some(err) = self.fail {
            return Err(err.into());
        }

        Ok(())
    }
}

impl Read for MockPort {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        if let Some(err) = self.fail {
            return Err(err.into());
        }

        let n = buf.len().min(self.from_robot.len());
        if n > 0 {
            buf[..n].copy_from_slice(&self.from_robot[..n]);
            self.from_robot.drain(..n);
            return Ok(n);
        }

        let mut q = self.shared.borrow_mut();
        let n = buf.len().min(q.len());
        for slot in &mut buf[..n] {
            *slot = q.pop_front().expect("checked against len");
        }

        if n == 0 {
            return Err(IoError::new(ErrorKind::WouldBlock, "no data available"));
        }

        Ok(n)
    }
}
