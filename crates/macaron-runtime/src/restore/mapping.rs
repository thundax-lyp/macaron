use super::*;
use macaron_core::storage::local::Platform;
pub(super) type Pair<'a> = (&'a str, Option<&'a str>, &'a str);
pub(super) type Pairs = std::collections::BTreeMap<String, String>;
#[derive(PartialEq)]
pub(super) struct Mapping {
    pub(super) path: PathBuf,
    pub(super) previous: Value,
    pub(super) pairs: Pairs,
    pub(super) row: Value,
    pub(super) pin: Value,
}
impl Mapping {
    pub(super) fn pin_default(&self, platform: Platform) -> Option<()> {
        if (platform.files.absent)(&self.path).ok()? {
            persist(platform, &self.path, &self.row)?;
        }
        ((platform.files.read_setup)(&self.path).ok()? == self.row).then_some(())
    }
    fn record(&self) -> Value {
        json!({"target":self.row["syncId"],"pairs":self.pairs,"pin":self.pin})
    }
    // Independent items may have just installed exactly this mapping.
    // Keep an overwrite of any different mapping bound to its prior value.
    pub(super) fn consent_prior(&self, independent: bool) -> &Value {
        if independent && self.previous == self.record() {
            &Value::Null
        } else {
            &self.previous
        }
    }
    pub(super) fn save(&self, platform: Platform, dir: &Path) -> Option<()> {
        let value = self.record();
        if self.previous == value {
            return Some(());
        }
        let tmp = dir.join(format!(".mapping-{}", Uuid::new_v4()));
        persist(platform, &tmp, &value)?;
        (platform.files.publish_record)(&tmp, &self.path).ok()?;
        ((platform.files.read_setup)(&self.path).ok()? == value).then_some(())
    }
}
pub(super) fn mapping(
    platform: Platform,
    dir: &Path,
    c: &Value,
    v: &VersionRef,
    sync: &str,
    sources: &[String],
    map: &[Pair<'_>],
) -> Option<Mapping> {
    if sync == directory::DEFAULT {
        if sources != [directory::DEFAULT] {
            return None;
        }
        let saved = default_target(platform, dir, c, sync)?;
        let to = match map {
            [] => saved.as_deref()?,
            [(id, from, to)] if *id == sync && from.is_none_or(|f| f == sync) => *to,
            _ => return None,
        };
        if saved.as_deref().is_some_and(|s| s != to) {
            return None;
        }
        let rows = Settings::open(platform, &dir.join("identity"), c["dataset"].as_str()?, &[])
            .ok()?
            .bindings();
        let mut matches = rows.into_iter().filter(|b| b["roots"] == json!([to]));
        let row = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        return Some(Mapping {
            path: crate::setup::state_path(dir, c, "default-target")?,
            previous: Value::Null,
            pairs: Pairs::from([(sync.to_owned(), to.to_owned())]),
            row,
            pin: json!([sync, null, to]),
        });
    }
    let sources = crate::setup::sorted(sources.to_vec())?;
    let dataset = c["dataset"].as_str()?;
    let key = digest(json!(["roots-v1", v.dataset, v.device, sync]));
    let path = crate::setup::state_path(dir, c, &format!("roots-{key}"))?;
    let previous = if (platform.files.absent)(&path).ok()? {
        Value::Null
    } else {
        (platform.files.read_setup)(&path).ok()?
    };
    let saved = !previous.is_null();
    let mut pairs: Pairs = if saved {
        serde_json::from_value(previous["pairs"].clone()).ok()?
    } else {
        Pairs::new()
    };
    let own = c["device"] == v.device && dataset == v.dataset;
    if map.is_empty() && !saved {
        if !own {
            return None;
        }
        for source in &sources {
            pairs.insert(source.clone(), source.clone());
        }
    }
    if saved {
        let pin = &previous["pin"];
        if previous["target"].as_str()?.is_empty()
            || match pairs.len() {
                1 => {
                    let (from, to) = pairs.first_key_value()?;
                    *pin != json!([sync, from, to]) && *pin != json!([sync, null, to])
                }
                _ => *pin != json!(pairs),
            }
        {
            return None;
        }
    }
    let mut seen = std::collections::HashSet::new();
    for &(project, from, to) in map {
        let source = from.or_else(|| (sources.len() == 1).then_some(sources[0].as_str()))?;
        if project != sync || !seen.insert(source) || !sources.iter().any(|s| s == source) {
            return None;
        }
        pairs.insert(source.into(), to.into());
    }
    if !pairs.keys().eq(sources.iter()) || !sources.iter().all(|s| source_valid(s)) {
        return None;
    }
    let targets = crate::setup::sorted(pairs.values().cloned().collect())?;
    let settings = Settings::open(platform, &dir.join("identity"), dataset, &[]).ok()?;
    let rows = settings.bindings();
    // A local binding may have extra roots. Never grant them by prefix or name.
    // Require explicit per-source authorization on that particular local project.
    let mut matches = rows.iter().filter(|b| {
        if own {
            return b["syncId"] == sync
                && b["roots"] == json!(targets)
                && pairs.iter().all(|(from, to)| from == to);
        }
        if saved && seen.len() != sources.len() && b["syncId"] != previous["target"] {
            return false;
        }
        let Some(id) = b["syncId"].as_str() else {
            return false;
        };
        let aliases = settings.aliases(id);
        let exact = b["roots"] == json!(targets);
        pairs.iter().all(|(from, to)| {
            aliases.get(from).map_or(exact, |p| p == to)
                && b["roots"]
                    .as_array()
                    .is_some_and(|roots| roots.iter().any(|r| r == to))
        })
    });
    let row = matches.next()?.clone();
    if matches.next().is_some() {
        return None;
    }
    let pin = if map.is_empty() && saved {
        previous["pin"].clone()
    } else {
        match map {
            [] => Value::Null,
            [one] if sources.len() == 1 => json!(one),
            _ => json!(pairs),
        }
    };
    Some(Mapping {
        path,
        previous,
        pairs,
        row,
        pin,
    })
}
// Parse source paths independently of the destination OS.
pub(super) fn source_parts(value: &str) -> Option<(bool, Vec<&str>)> {
    use typed_path::{Utf8UnixPath, Utf8WindowsPath, Utf8WindowsPrefix as Prefix};
    let unix = Utf8UnixPath::new(value).is_absolute();
    let split = |ch| ch == '/' || (!unix && ch == '\\');
    // Components may normalize ".". Reject raw dot segments before parsing.
    if value.chars().any(char::is_control)
        || value.starts_with("//")
        || value.split(split).any(|s| matches!(s, "." | ".."))
    {
        return None;
    }
    if unix {
        return Some((true, value.split('/').filter(|s| !s.is_empty()).collect()));
    }
    let path = Utf8WindowsPath::new(value);
    if !path.is_absolute() {
        return None;
    }
    let (drive, raw) = match path.components().prefix_kind()? {
        Prefix::Disk(_) => (true, value),
        Prefix::VerbatimDisk(_) => (true, value.strip_prefix(r"\\?\")?),
        Prefix::UNC(_, _) => (false, value.strip_prefix(r"\\")?),
        Prefix::VerbatimUNC(_, _) => (false, value.strip_prefix(r"\\?\UNC\")?),
        _ => return None,
    };
    let parts: Vec<_> = raw.split(split).filter(|s| !s.is_empty()).collect();
    if !drive && (parts.len() < 2 || parts[0] == "?") {
        return None;
    }
    if parts
        .iter()
        .skip(usize::from(drive))
        .any(|p| p.contains(':') || p.ends_with(['.', ' ']))
    {
        return None;
    }
    Some((false, parts))
}

pub(crate) fn source_valid(path: &str) -> bool {
    source_parts(path).is_some()
}
pub(super) fn deepest<'a>(pairs: &'a Pairs, cwd: &str) -> Option<(&'a str, &'a str)> {
    let (unix, full) = source_parts(cwd)?;
    let mut found = None;
    let mut depth = None;
    let mut ambiguous = false;
    for (root, to) in pairs {
        let (kind, parts) = source_parts(root)?;
        if kind != unix
            || parts.len() > full.len()
            || !parts
                .iter()
                .zip(&full)
                .all(|(a, b)| a == b || (!unix && a.eq_ignore_ascii_case(b)))
        {
            continue;
        }
        if depth == Some(parts.len()) {
            ambiguous = true
        }
        if depth.is_none_or(|n| parts.len() > n) {
            depth = Some(parts.len());
            ambiguous = false;
            found = Some((root.as_str(), to.as_str()))
        }
    }
    if ambiguous {
        None
    } else {
        found
    }
}
pub(super) fn mapped(
    platform: Platform,
    root: &Path,
    cwd: &Path,
    target: &Path,
) -> Option<PathBuf> {
    let (unix, base) = source_parts(root.to_str()?)?;
    let (cwd_unix, full) = source_parts(cwd.to_str()?)?;
    if unix != cwd_unix
        || !target.is_absolute()
        || target
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return None;
    }
    let mut path = target.to_owned();
    (platform.files.fingerprint)(&path).ok()?;
    let prefix = full.get(..base.len())?;
    if !base
        .iter()
        .zip(prefix)
        .all(|(a, b)| a == b || (!unix && a.eq_ignore_ascii_case(b)))
    {
        return None;
    }
    for part in &full[base.len()..] {
        if part.contains(['\\', ':']) {
            return None;
        }
        path.push(part);
        (platform.files.fingerprint)(&path).ok()?;
    }
    Some(path)
}
