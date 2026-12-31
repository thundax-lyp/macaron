#![cfg(any(unix, windows))]
use macaron_runtime::{
    binding::{Candidate, Settings},
    identity::Device,
};
use std::{fs, path::PathBuf};
use uuid::Uuid;
mod binding;
mod preferences;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(Uuid::new_v4().to_string());
        fs::create_dir(&path).unwrap();
        Device::initialize_with(macaron_adapters::PLATFORM.open(&path).unwrap(), || {
            Some("local".into())
        })
        .unwrap();
        Self(path)
    }
    fn open<'a>(&self, grants: &'a [Candidate]) -> Settings<'a> {
        Settings::open(macaron_adapters::PLATFORM, &self.0, "dataset", grants).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
