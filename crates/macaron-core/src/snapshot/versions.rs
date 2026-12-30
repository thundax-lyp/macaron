//! Compatibility of local representations, never authorization for native writes.
use crate::provider::Capabilities;

pub const FORMAT: u32 = 2;
pub const ENCODING: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum Access {
    Reject,
    ReadOnly,
    /// Eligible for further source, target and authorization checks.
    Candidate,
}

/// Evidence from the actual target and operation, independent of client flags.
/// Default represents no evidence, including a successful handshake alone.
#[derive(Default)]
pub struct VerifiedMethods {
    pub read: bool,
    pub inject: bool,
}

/// None denotes an unversioned codec in the synthetic format only.
pub fn decide(
    format: u32,
    encoding: Option<u32>,
    client: &Capabilities,
    verified: &VerifiedMethods,
) -> Access {
    match (format, encoding) {
        (1, None) => Access::ReadOnly,
        (FORMAT, Some(ENCODING))
            if client.read && client.inject && verified.read && verified.inject =>
        {
            Access::Candidate
        }
        (FORMAT, Some(ENCODING)) => Access::ReadOnly,
        _ => Access::Reject,
    }
}
