//! Publication journal access. A handle owns its lock until dropped.
use std::{io::Read, path::Path};
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidIntent,
    IdentityMismatch,
    Busy,
    Io,
    Corrupt,
    Truncated,
    Unknown,
    Failed,
    Rejected,
}
impl From<std::io::Error> for Error {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}

pub trait Log: Read {
    fn append(&mut self, bytes: &[u8]) -> Result<(), Error>;
}
pub trait Storage: Sync + Send {
    fn create(&self, path: &Path, header: &[u8]) -> Result<(), Error>;
    fn open(&self, path: &Path, exclusive: bool) -> Result<Box<dyn Log>, Error>;
}
