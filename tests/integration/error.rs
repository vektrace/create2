use crate::common::MockPort;
use create2::{Create, Error};
use std::io::ErrorKind;

#[test]
fn write_failure() {
    let mut port = MockPort::default();
    port.fail = Some(ErrorKind::Other);
    let mut create = Create::new(port);

    let err = create.start().unwrap_err();
    assert!(matches!(err, Error::Io(_)));
}
