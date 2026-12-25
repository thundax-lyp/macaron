//! Map cancelled I/O to a terminal error. Otherwise read_line and write_all
//! retry Interrupted and can block on an inherited pipe after the host exits.
use std::io::{self, Read, Write};
pub(super) struct Pipe<T>(pub T);
fn terminal(e: io::Error) -> io::Error {
    if e.kind() == io::ErrorKind::Interrupted {
        io::ErrorKind::BrokenPipe.into()
    } else {
        e
    }
}
impl<T: Read> Read for Pipe<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(terminal)
    }
}
impl<T: Write> Write for Pipe<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf).map_err(terminal)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
