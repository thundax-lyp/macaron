//! Business facts and rules. External operations are supplied by callers.
pub mod assets;
pub mod capture;
pub mod contracts;
pub mod credential;
pub mod identity;
pub mod project;
pub mod provider;
pub mod storage;
pub mod snapshot {
    pub mod directory;
    pub mod model;
    pub mod objects;
    pub mod portable;
    pub mod segments;
    pub mod versions;
}
pub mod sync {
    pub mod baseline;
    pub mod coordination;
    pub mod fields;
    pub mod lineage;
    pub mod preferences;
    pub mod sources;
}
pub mod protection {
    pub mod comparison;
    pub mod risk;
}
pub use protection::risk;
pub use snapshot::{objects, portable, segments, versions};
pub use sync::{lineage, preferences};
pub mod journal;
pub mod remote;
pub mod session;
