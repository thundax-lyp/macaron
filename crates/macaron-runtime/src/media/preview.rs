//! In-memory inventory for an already authorized selection. A match is
//! evidence about captured bytes only, never permission to publish or read.
use crate::{
    assets::{Gap, Position, ReadFailure, Uploads},
    capture::History,
    media,
    objects::{AssetRef, ObjectRef},
    storage::Memory,
};
use macaron_core::storage::local::Platform;
use std::collections::{HashMap, HashSet};

pub(crate) struct EmbeddedOnly;

impl Uploads for EmbeddedOnly {
    fn authorized(&self, _: &Position, _: &str) -> bool {
        false
    }

    fn read(&mut self, _: &Position, _: &str, _: usize) -> Result<Vec<u8>, ReadFailure> {
        Err(ReadFailure::Denied)
    }
}

#[derive(Debug)]
pub struct Resource {
    pub blob: ObjectRef,
    /// Each occurrence retains its own thread, turn, item, pointer and source.
    pub owners: Vec<Position>,
}

#[derive(Debug, Default)]
pub struct Preview {
    pub(crate) missing: Vec<Position>,
    resources: Vec<Resource>,
    gaps: Vec<(Position, Gap)>,
}

impl Preview {
    /// Unique content in first encounter order, including empty tool blobs.
    pub fn resources(&self) -> &[Resource] {
        &self.resources
    }

    pub(crate) fn inventory(&self) -> impl Fn(&crate::media_restore::Expected) -> bool + '_ {
        let slots: HashSet<_> = self
            .resources
            .iter()
            .flat_map(|r| r.owners.iter().map(|p| (p, &r.blob)))
            .collect();
        move |e| slots.contains(&(&e.position, &e.blob))
    }

    /// Includes denied local paths and unsupported remote dependencies.
    pub fn gaps(&self) -> &[(Position, Gap)] {
        &self.gaps
    }

    /// Compare a proposed M1 reference with an independently collected slot.
    /// Never resolve a caller-provided pointer or accept a digest alone.
    pub fn check(&self, candidate: &AssetRef) -> Result<(), Gap> {
        let position: Position =
            serde_json::from_str(&candidate.location).map_err(|_| Gap::UnknownSource)?;
        if serde_json::to_string(&position).map_err(|_| Gap::Corrupt)? != candidate.location {
            return Err(Gap::UnknownSource);
        }
        for resource in &self.resources {
            if resource.owners.contains(&position) {
                return if resource.blob == candidate.blob {
                    Ok(())
                } else {
                    Err(Gap::DigestMismatch)
                };
            }
        }
        Err(self
            .gaps
            .iter()
            .find(|(p, _)| p == &position)
            .map_or(Gap::UnknownSource, |(_, gap)| *gap))
    }
}

/// Supply distinct histories from one authorized project. Ambiguous identities
/// reject the selection. Individual media failures do not hide other slots.
/// Keep source identities inside Core, out of logs and untrusted responses.
pub fn preview(platform: Platform, histories: &[History]) -> Result<Preview, Gap> {
    with_uploads(platform, histories, &mut EmbeddedOnly)
}
pub(crate) fn with_uploads(
    platform: Platform,
    histories: &[History],
    uploads: &mut dyn Uploads,
) -> Result<Preview, Gap> {
    let mut threads = HashSet::new();
    let mut indices = HashMap::new();
    let mut out = Preview::default();
    for history in histories {
        let id = history.metadata["id"].as_str().ok_or(Gap::UnknownSource)?;
        if !threads.insert(id) {
            return Err(Gap::UnknownSource);
        }
        let mut scratch = Memory::default();
        let report = media::collect(platform, history, uploads, &mut scratch)?;
        out.gaps.extend(report.gaps);
        for (record, group) in crate::objects::Record::with_grants(&report.records, &report.grants)
            .ok_or(Gap::Denied)?
        {
            for (slot, grant) in group.iter().enumerate() {
                let expected = grant.expected();
                let owner = expected.position.clone();
                if let Err(gap) = media::read(platform, &scratch, record, slot, grant) {
                    out.gaps.push((owner, gap));
                    continue;
                }
                if expected.missing {
                    out.missing.push(owner.clone());
                }
                let index = indices.entry(expected.blob.clone()).or_insert_with(|| {
                    out.resources.push(Resource {
                        blob: expected.blob.clone(),
                        owners: Vec::new(),
                    });
                    out.resources.len() - 1
                });
                out.resources[*index].owners.push(owner);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
#[test]
fn captured_slot_requires_position_length_and_digest() {
    let mut expected = crate::media_restore::Expected {
        position: Position {
            thread: "t".into(),
            turn: "turn".into(),
            item: "item".into(),
            pointer: "/result".into(),
            source_key: None,
            kind: crate::assets::Kind::Generated,
        },
        blob: ObjectRef::seal(b"abc"),
        missing: false,
    };
    let preview = Preview {
        resources: vec![Resource {
            blob: expected.blob.clone(),
            owners: vec![expected.position.clone()],
        }],
        ..Default::default()
    };
    let captured = preview.inventory();
    assert!(captured(&expected));
    expected.blob.length += 1;
    assert!(!captured(&expected));
    expected.blob = ObjectRef::seal(b"xyz");
    assert!(!captured(&expected));
    expected.blob = ObjectRef::seal(b"abc");
    expected.position.thread = "other".into();
    assert!(!captured(&expected));
}
