//! Local publication facts. Keep one stable journal in a trusted private directory.
//! Create only at provisioning. A missing journal during recovery is an error.
//! The chain detects accidental damage, not rollback or malicious replacement.
use crate::contracts::{Action, Failure, Task, WriteAttempt};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Write},
    path::Path,
};

type Hash = [u8; 32];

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

/// Use stable opaque identifiers. Boundary identifies the authorized plan,
/// including expected predecessor and content. Never pass credentials.
#[derive(Clone, PartialEq, Eq)]
pub struct Intent {
    batch: String,
    key: Hash,
    identity: Hash,
}
impl Intent {
    pub fn new(batch: &str, destination: &str, boundary: &str, task: &Task) -> Result<Self, Error> {
        let action = match task.action {
            Action::Backup => "backup",
            Action::Sync => "sync",
            Action::Restore => return Err(Error::InvalidIntent),
        };
        if task.selected.is_empty() {
            return Err(Error::InvalidIntent);
        }
        let mut digest = Sha256::new();
        let mut field = |s: &str| {
            if s.trim().is_empty() {
                return Err(Error::InvalidIntent);
            }
            digest.update((s.len() as u64).to_le_bytes());
            digest.update(s.as_bytes());
            Ok(())
        };
        for s in [batch, destination, boundary, action] {
            field(s)?
        }
        for item in &task.selected {
            field(&item.operation_id)?;
            field(&item.revision.logical_thread_id.0)?;
            field(&item.revision.source_revision)?;
            match &item.target_thread_id {
                Some(id) => {
                    field("some")?;
                    field(&id.0)?;
                }
                None => field("none")?,
            }
        }
        Ok(Self {
            batch: batch.into(),
            key: Sha256::digest(batch).into(),
            identity: digest.finalize().into(),
        })
    }
    // This is a Local project metadata operation, not an empty thread task.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn local_empty_archive(
        batch: &str,
        destination: &str,
        proof: &crate::backup::formal::EmptyArchive,
    ) -> Result<Self, Error> {
        if batch.trim().is_empty() || destination.trim().is_empty() {
            return Err(Error::InvalidIntent);
        }
        let input = serde_json::to_vec(&("local-empty-archive-v1", batch, destination, proof))
            .map_err(|_| Error::InvalidIntent)?;
        Ok(Self {
            batch: batch.into(),
            key: Sha256::digest(batch).into(),
            identity: Sha256::digest(input).into(),
        })
    }
    pub fn batch(&self) -> &str {
        &self.batch
    }
    pub fn identity(&self) -> Hash {
        self.identity
    }
}

/// Observed immutable publication. Construct from the backend record, including
/// its stored identity, never from the requested identity alone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub identity: Hash,
    pub version: Hash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    /// Local first batch only. Intent must be synced before entering CAS.
    LocalPrepared,
    /// Local move pinned to the verified device reference preceding its CAS.
    MoveIntent(Hash),
    Intent,
    /// Unresolved Git operation, bound to its exact pre-push observation.
    GitIntent(Hash),
    /// No push can start until GitIntent is synced under the same lock.
    GitPrepared(Hash),
    Unknown,
    Failed,
    Rejected,
    Published(Hash),
}
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Published(Hash),
    Reused(Hash),
}

const HEADER: &[u8] = b"MACARON-J1\n";
// tag, batch digest, identity, version, chained checksum
const SIZE: usize = 129;
#[derive(Default)]
struct History {
    entries: HashMap<Hash, (Hash, Point)>,
    chain: Hash,
    incomplete: bool,
    local_preparation: bool,
}
impl History {
    fn checksum(&self, data: &[u8]) -> Hash {
        Sha256::new()
            .chain_update(self.chain)
            .chain_update(data)
            .finalize()
            .into()
    }
    fn read(file: &mut File) -> Result<Self, Error> {
        let mut header = [0; HEADER.len()];
        file.read_exact(&mut header)?;
        if header != HEADER {
            return Err(Error::Corrupt);
        }
        let mut h = Self::default();
        loop {
            let mut record = [0; SIZE];
            if file.read(&mut record[..1])? == 0 {
                return Ok(h);
            }
            if let Err(e) = file.read_exact(&mut record[1..]) {
                if e.kind() != std::io::ErrorKind::UnexpectedEof {
                    return Err(Error::Io);
                }
                h.incomplete = true;
                return Ok(h);
            }
            let checksum = h.checksum(&record[..97]);
            if record[97..] != checksum {
                return Err(Error::Corrupt);
            }
            let key: Hash = record[1..33].try_into().unwrap();
            let identity: Hash = record[33..65].try_into().unwrap();
            let version: Hash = record[65..97].try_into().unwrap();
            if !matches!(record[0], 4..=6 | 8) && version != [0; 32] {
                return Err(Error::Corrupt);
            }
            let point = match record[0] {
                0 => Point::Intent,
                7 => Point::LocalPrepared,
                8 => Point::MoveIntent(version),
                1 => Point::Unknown,
                2 => Point::Failed,
                3 => Point::Rejected,
                4 => Point::Published(version),
                5 => Point::GitIntent(version),
                6 => Point::GitPrepared(version),
                _ => return Err(Error::Corrupt),
            };
            match (h.entries.get(&key), point) {
                (
                    None,
                    Point::MoveIntent(_)
                    | Point::Intent
                    | Point::GitIntent(_)
                    | Point::GitPrepared(_)
                    | Point::LocalPrepared,
                ) => (),
                (Some((id, Point::MoveIntent(_))), Point::Published(_) | Point::Rejected)
                    if *id == identity => {}
                (Some((id, Point::LocalPrepared)), Point::Intent | Point::Failed)
                    if *id == identity => {}
                (Some((id, Point::GitPrepared(base))), Point::GitIntent(sent))
                    if *id == identity && *base == sent => {}
                (Some((id, Point::GitPrepared(_))), Point::Failed | Point::Rejected)
                    if *id == identity => {}
                (Some((id, Point::Intent | Point::GitIntent(_))), p)
                    if *id == identity
                        && !matches!(
                            p,
                            Point::MoveIntent(_)
                                | Point::LocalPrepared
                                | Point::Intent
                                | Point::GitIntent(_)
                                | Point::GitPrepared(_)
                        ) => {}
                (Some((id, Point::Unknown)), Point::Published(_)) if *id == identity => (),
                _ => return Err(Error::Corrupt),
            }
            h.local_preparation |= point == Point::LocalPrepared;
            h.entries.insert(key, (identity, point));
            h.chain = checksum;
        }
    }
    fn point(&self, intent: &Intent) -> Result<Option<Point>, Error> {
        match self.entries.get(&intent.key) {
            Some((id, _)) if *id != intent.identity => Err(Error::IdentityMismatch),
            Some((_, point)) => Ok(Some(*point)),
            None if self.incomplete => Err(Error::Truncated),
            None => Ok(None),
        }
    }
    fn append(&mut self, file: &mut File, i: &Intent, p: Point) -> Result<(), Error> {
        let mut record = [0; SIZE];
        record[0] = match p {
            Point::Intent => 0,
            Point::LocalPrepared => 7,
            Point::MoveIntent(base) => {
                record[65..97].copy_from_slice(&base);
                8
            }
            Point::GitPrepared(base) => {
                record[65..97].copy_from_slice(&base);
                6
            }
            Point::GitIntent(base) => {
                record[65..97].copy_from_slice(&base);
                5
            }
            Point::Unknown => 1,
            Point::Failed => 2,
            Point::Rejected => 3,
            Point::Published(v) => {
                record[65..97].copy_from_slice(&v);
                4
            }
        };
        record[1..33].copy_from_slice(&i.key);
        record[33..65].copy_from_slice(&i.identity);
        self.chain = self.checksum(&record[..97]);
        record[97..].copy_from_slice(&self.chain);
        file.write_all(&record)?;
        file.sync_all()?;
        Ok(())
    }
}

pub struct Journal;
impl Journal {
    pub fn create(path: &Path) -> Result<(), Error> {
        let mut file = crate::local::create_file(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.write_all(HEADER)?;
        file.sync_all()?;
        #[cfg(unix)]
        File::open(path.canonicalize()?.parent().ok_or(Error::Io)?)?.sync_all()?;
        Ok(())
    }
    /// Historical facts only. A partial tail never grants permission to write.
    pub fn inspect(path: &Path, i: &Intent) -> Result<Option<Point>, Error> {
        let mut file = File::open(path)?;
        file.try_lock_shared().map_err(|_| Error::Busy)?;
        History::read(&mut file)?.point(i)
    }
    /// Hold the local lock through reconciliation or one conditional publish.
    /// The adapter must enforce the authorized boundary atomically at the target.
    /// A lookup must read the original batch, even when a newer head exists.
    pub fn run(
        path: &Path,
        i: &Intent,
        lookup: impl FnOnce(&str) -> Option<Receipt>,
        publish: impl FnOnce(&Intent) -> Result<Hash, Failure>,
    ) -> Result<Outcome, Error> {
        Self::run_at(path, i, None, lookup, |intent, _| publish(intent))
    }
    pub(crate) fn run_at(
        path: &Path,
        i: &Intent,
        git_base: Option<Hash>,
        lookup: impl FnOnce(&str) -> Option<Receipt>,
        publish: impl FnOnce(&Intent, &mut dyn FnMut() -> Result<(), Failure>) -> Result<Hash, Failure>,
    ) -> Result<Outcome, Error> {
        let mut file = File::options().read(true).append(true).open(path)?;
        file.try_lock().map_err(|_| Error::Busy)?;
        let mut h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        match h.point(i)? {
            Some(Point::GitPrepared(_) | Point::LocalPrepared) => return Err(Error::Unknown),
            Some(Point::Rejected) => return Err(Error::Rejected),
            Some(Point::Failed) => return Err(Error::Failed),
            Some(point) => {
                let r = lookup(i.batch()).ok_or(Error::Unknown)?;
                if r.identity != i.identity {
                    return Err(Error::IdentityMismatch);
                }
                if let Point::Published(old) = point {
                    if old != r.version {
                        return Err(Error::IdentityMismatch);
                    }
                } else {
                    h.append(&mut file, i, Point::Published(r.version))?;
                }
                return Ok(Outcome::Reused(r.version));
            }
            None => h.append(
                &mut file,
                i,
                git_base.map_or(Point::Intent, Point::GitPrepared),
            )?,
        }
        let mut version = [0; 32];
        let result = WriteAttempt::default().run(|| {
            version = publish(i, &mut || {
                let base = git_base.ok_or_else(|| Failure::Unknown(String::new()))?;
                h.append(&mut file, i, Point::GitIntent(base))
                    .map_err(|_| Failure::Unknown(String::new()))
            })?;
            Ok(())
        });
        let (point, outcome) = match result {
            Ok(()) => (Point::Published(version), Ok(Outcome::Published(version))),
            // Keep the durable Git observation until a fresh, authoritative read.
            Err(Failure::Unknown(_)) if git_base.is_some() => return Err(Error::Unknown),
            Err(Failure::Unknown(_)) => (Point::Unknown, Err(Error::Unknown)),
            Err(Failure::Failed(_)) => (Point::Failed, Err(Error::Failed)),
            Err(Failure::Rejected(_)) => (Point::Rejected, Err(Error::Rejected)),
        };
        h.append(&mut file, i, point)?;
        outcome
    }
}

// A dedicated Local journal covers exactly one device catalog. Its snapshot
// UUID commits to the keyed review ID and boundary via Intent::identity.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Intent {
    pub(crate) fn snapshot(&self) -> uuid::Uuid {
        uuid::Builder::from_random_bytes(self.identity[..16].try_into().unwrap()).into_uuid()
    }
}
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[derive(Default)]
pub(crate) struct Recovery {
    pub epoch: Hash,
    pub failed: std::collections::HashSet<String>,
    pub receipt: Option<String>,
    pub repaired: bool,
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Journal {
    // Dispatch only. A Failed terminal record alone cannot distinguish an
    // ordinary Local write from a first batch. Recovery still verifies the
    // entire staging set under its own exclusive lock.
    pub(crate) fn has_local_preparation(path: &Path) -> Result<bool, Error> {
        let mut file = File::open(path)?;
        file.try_lock_shared().map_err(|_| Error::Busy)?;
        let h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        Ok(h.local_preparation)
    }
    // Never infer non-publication from a missing reference alone. The caller
    // holds the repository lock and authenticates all staged attempts together.
    pub(crate) fn recover_local_first(
        path: &Path,
        verify: impl FnOnce(&[Hash]) -> bool,
    ) -> Result<(), Error> {
        let mut file = File::options().read(true).append(true).open(path)?;
        file.try_lock().map_err(|_| Error::Busy)?;
        let mut h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        let mut attempts = vec![];
        let mut pending = None;
        for (&key, &(identity, point)) in &h.entries {
            match point {
                Point::LocalPrepared if pending.is_none() => {
                    pending = Some(Intent {
                        key,
                        identity,
                        batch: String::new(),
                    })
                }
                Point::Failed => (),
                _ => return Err(Error::Unknown),
            }
            attempts.push(identity);
        }
        if !verify(&attempts) {
            return Err(Error::Unknown);
        }
        if let Some(i) = pending {
            h.append(&mut file, &i, Point::Failed)?;
        }
        Ok(())
    }

    pub(crate) fn run_local_first(
        path: &Path,
        i: &Intent,
        publish: impl FnOnce(&mut dyn FnMut() -> Result<(), Failure>) -> Result<Hash, Failure>,
    ) -> Result<(), Error> {
        let mut file = File::options().read(true).append(true).open(path)?;
        file.try_lock().map_err(|_| Error::Busy)?;
        let mut h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        if h.point(i)?.is_some() || h.entries.values().any(|(_, p)| *p != Point::Failed) {
            return Err(Error::Unknown);
        }
        h.append(&mut file, i, Point::LocalPrepared)?;
        let mut entered = false;
        let result = publish(&mut || {
            if entered {
                return Err(Failure::Unknown(String::new()));
            }
            entered = true;
            h.append(&mut file, i, Point::Intent)
                .map_err(|_| Failure::Unknown(String::new()))
        });
        match result {
            Ok(hash) if entered => h.append(&mut file, i, Point::Published(hash)),
            Err(_) if !entered => {
                h.append(&mut file, i, Point::Failed)?;
                Err(Error::Failed)
            }
            // Includes a failed Intent sync. Never append over a partial tail.
            _ => Err(Error::Unknown),
        }
    }

    pub(crate) fn run_move(
        path: &Path,
        i: &Intent,
        base: Hash,
        publish: impl FnOnce() -> Result<Hash, Failure>,
    ) -> Result<(), Error> {
        let mut file = File::options().read(true).append(true).open(path)?;
        file.try_lock().map_err(|_| Error::Busy)?;
        let mut h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        if h.point(i)?.is_some() {
            return Err(Error::Unknown);
        }
        h.append(&mut file, i, Point::MoveIntent(base))?;
        // Keep the intent for locked reconciliation. Only definite failures
        // let the current writer discard its own staged markers.
        let hash = publish().map_err(|failure| match failure {
            Failure::Failed(_) => Error::Failed,
            Failure::Rejected(_) => Error::Rejected,
            Failure::Unknown(_) => Error::Unknown,
        })?;
        h.append(&mut file, i, Point::Published(hash))
    }

    pub(crate) fn reconcile(
        path: &Path,
        versions: &[crate::objects::VersionRef],
        answer: Option<&str>,
    ) -> Result<Recovery, Error> {
        Self::reconcile_at(path, versions, answer, |_, _| false)
    }
    pub(crate) fn reconcile_at(
        path: &Path,
        versions: &[crate::objects::VersionRef],
        answer: Option<&str>,
        confirmed_absent: impl Fn(Hash, &str) -> bool,
    ) -> Result<Recovery, Error> {
        Self::reconcile_locked(path, versions, answer, None, confirmed_absent)
    }
    pub(crate) fn reconcile_locked(
        path: &Path,
        versions: &[crate::objects::VersionRef],
        answer: Option<&str>,
        move_base: Option<Hash>,
        confirmed_absent: impl Fn(Hash, &str) -> bool,
    ) -> Result<Recovery, Error> {
        let mut recovery = Recovery::default();
        let ticket = answer.map(|s| Hash::from(Sha256::digest(s.as_bytes())));
        let mut file = File::options().read(true).append(true).open(path)?;
        file.try_lock().map_err(|_| Error::Busy)?;
        let mut h = History::read(&mut file)?;
        if h.incomplete {
            return Err(Error::Truncated);
        }
        let mut seen = std::collections::HashSet::new();
        let mut resolved = vec![];
        for (&key, &(identity, point)) in &h.entries {
            let intent = Intent {
                key,
                identity,
                batch: String::new(),
            };
            let snapshot = intent.snapshot().to_string();
            if point == Point::Failed {
                recovery.failed.insert(snapshot);
                continue;
            }
            if point == Point::Rejected {
                continue;
            }
            let Some(v) = versions.iter().find(|v| v.snapshot == snapshot) else {
                if let Point::MoveIntent(base) = point {
                    if move_base == Some(base) {
                        resolved.push((intent, Point::Rejected));
                        continue;
                    }
                }
                if let Point::GitPrepared(base) = point {
                    if confirmed_absent(base, &snapshot) {
                        resolved.push((intent, Point::Rejected));
                        continue;
                    }
                }
                return Err(Error::Unknown);
            };
            if matches!(point, Point::GitPrepared(_) | Point::LocalPrepared) {
                return Err(Error::IdentityMismatch);
            }
            if ticket == Some(key) {
                recovery.receipt = Some(snapshot.clone());
                recovery.repaired = !matches!(point, Point::Published(_));
            }
            if !seen.insert(snapshot) {
                return Err(Error::IdentityMismatch);
            }
            match point {
                Point::Published(hash) if hash != v.manifest.sha256 => {
                    return Err(Error::IdentityMismatch)
                }
                Point::Published(_) => (),
                _ => resolved.push((intent, Point::Published(v.manifest.sha256))),
            }
        }
        if seen.len() != versions.len() {
            return Err(Error::IdentityMismatch);
        }
        for (i, point) in resolved {
            h.append(&mut file, &i, point)?;
        }
        recovery.epoch = h.chain;
        Ok(recovery)
    }
}
