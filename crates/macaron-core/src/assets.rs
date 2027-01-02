use crate::{objects::AssetRef, storage::Error};
use serde::{Deserialize, Serialize};
pub const MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Inline,
    LocalImage,
    Generated,
    ToolImage,
    ToolBlob,
    Unknown,
}

/// Serialized as AssetRef.location. Pointer is relative to the original item.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub thread: String,
    pub turn: String,
    pub item: String,
    pub pointer: String,
    pub source_key: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    Eligible404,
    Denied,
    Corrupt,
    TooLarge,
    Unsupported,
    UnknownSource,
    Unavailable,
    Archive(Error),
    DigestMismatch,
}

pub struct Slot {
    pub position: Position,
    pub result: Result<AssetRef, Gap>,
}

pub enum ReadFailure {
    /// Positive evidence from source host, never inferred from RPC code alone.
    ConfirmedAbsent,
    Denied,
    TooLarge,
    Unavailable,
}

/// Trusted provider boundary. Check exact binding, source host, authorization
/// and exclusion of Codex internal data before allowing bounded fs/readFile.
/// Recheck at read time if access can change.
pub trait Uploads {
    fn authorized(&self, position: &Position, path: &str) -> bool;
    fn read(
        &mut self,
        position: &Position,
        path: &str,
        limit: usize,
    ) -> Result<Vec<u8>, ReadFailure>;
}

/// Decoding is bounded by the host. A successful check returns the detected MIME.
pub trait Images: Sync + Send {
    fn check(&self, bytes: &[u8], mime: Option<&str>) -> Result<&'static str, Gap>;
    fn marker(&self) -> Result<Vec<u8>, Gap>;
}
pub type Decoder = &'static dyn Images;

pub type ReusedImages = std::collections::HashMap<Position, (String, crate::objects::ObjectRef)>;
