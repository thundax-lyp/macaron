//! In-memory contracts, scripted RPC and domain rules.
#[path = "../fixtures/assets.rs"]
mod asset_fixture;
#[path = "../fixtures/media.rs"]
mod media_fixture;
mod media {
    mod assets;
    mod media_preview;
    mod media_restore;
    mod records;
}
mod protection {
    mod redaction;
    mod risk;
}
mod provider {
    mod capture;
    mod protocol;
}
mod snapshot {
    mod objects;
    mod segments;
    mod versions;
}
mod sync {
    mod lineage;
}
mod contracts;
#[path = "../fixtures/entries.rs"]
mod entries;
mod query;
mod storage;
