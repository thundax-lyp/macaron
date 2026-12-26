//! Stateless Local confirmation. Each invocation needs a fresh authorized
//! capture, canonical destination, current generation and image policy.
use super::*;

pub enum Action<'a> {
    Preview,
    /// All --confirm pairs for this single project, without deduplication.
    Answer(&'a [(&'a str, &'a str)]),
}

#[derive(Debug)]
pub struct Preview {
    /// Absent when no new version would be written.
    pub id: Option<String>,
    pub reused: Option<VersionRef>,
    pub question: &'static str,
    pub options: &'static [(&'static str, &'static str)],
    /// All scanned inputs, including skipped threads.
    pub notice: Notice,
    pub warning: &'static str,
    /// Positions in the supplied project. Resolve labels only if authorized.
    pub candidates: Vec<usize>,
    pub query_only: Vec<usize>,
    pub skipped: Vec<(usize, Skip)>,
}

pub enum Review<'a> {
    Pending(Box<Preview>),
    Ready(Box<Reviewed<'a>>),
}

/// No original records or caller-replaceable payloads. Hold the current
/// authorization through commit. Drop on cancellation or loss of authority.
pub struct Reviewed<'a> {
    store: &'a mut dyn ObjectStore,
    request: Request<'a>,
    prepared: Prepared,
}

impl Reviewed<'_> {
    pub fn commit(self) -> Result<Outcome> {
        if self.request.expected.is_some()
            && versions(self.store, &self.request.scope)? != self.prepared.catalog.versions
        {
            return Err(Storage::Conflict.into());
        }
        commit(self.store, self.request, self.prepared)
    }
}

const OPTIONS: &[(&str, &str)] = &[
    ("mask", "仅保存通过检查的默认遮盖副本"),
    ("cancel", "取消保存"),
    ("defer", "暂缓"),
];
const QUESTION: &str = "是否将通过检查的会话保存至本机明文目标？未命中不保证没有敏感内容。";

// The fresh output UUID is not a source revision. Bind the full previous
// catalog and deterministic content instead. Segment descriptors include
// message projections and asset digests, even for external files. Use the
// private comparison key so the public ID cannot test guesses for a secret.
fn identifier(
    request: &Request,
    project: &Project,
    p: &Prepared,
    warning: &str,
    redaction: Option<&str>,
) -> Result<String> {
    let key = request.comparison_key;
    let mut binding = tag(
        key,
        &bytes(&(
            "local-backup:plain:mask:v1",
            redaction,
            OPTIONS,
            QUESTION,
            warning,
            request.device.source(),
            request.destination,
            request.expected,
            &p.catalog,
            &p.intent,
            &p.closed,
            &project.metadata,
            project.requested_sources,
            format!("{:?}", p.notice),
            format!("{:?}", p.outcome.skipped),
        ))?,
    );
    for h in &project.threads {
        binding = tag(
            key,
            &bytes(&(
                binding,
                matches!(h.verification, crate::capture::Verification::LegacyFullRead),
                h.archived,
                &h.metadata,
                &h.turns,
                &h.entries,
                h.raw_entries.as_ref().map(|r| &r.0),
            ))?,
        );
    }
    for s in &p.selected {
        binding = tag(
            key,
            &bytes(&(
                binding,
                &s.member.thread,
                s.member.business,
                &s.member.info,
                s.copy.masked,
                &s.copy.archive.index.parts,
                &p.info,
            ))?,
        );
    }
    Ok(binding.map(|b| format!("{b:02x}")).concat())
}

/// Interactive backup only. An answer carries a choice, never access rights.
/// Re-run with a fresh M1 observation even when the command line is unchanged.
/// A stale answer returns the current preview without a commit handle.
pub fn review_local<'a>(
    store: &'a mut dyn ObjectStore,
    request: Request<'a>,
    project: &Project,
    uploads: &mut dyn Uploads,
    allow_image: impl Fn(&Expected) -> bool,
    redaction: Option<&str>,
    action: Action<'_>,
) -> Result<Review<'a>> {
    review_at(
        store,
        request,
        project,
        uploads,
        allow_image,
        (redaction, CLOSED),
        action,
    )
}

pub(super) fn review_at<'a>(
    store: &'a mut dyn ObjectStore,
    request: Request<'a>,
    project: &Project,
    uploads: &mut dyn Uploads,
    allow_image: impl Fn(&Expected) -> bool,
    (redaction, closed): (Option<&str>, &str),
    action: Action<'_>,
) -> Result<Review<'a>> {
    if !matches!(redaction, None | Some("mask")) {
        return Err(Error::Denied);
    }
    let answer = match action {
        Action::Preview => None,
        Action::Answer([(id, value)]) if OPTIONS.iter().any(|(v, _)| v == value) => {
            Some((*id, *value))
        }
        Action::Answer(_) => return Err(Error::Invalid),
    };
    let prepared = prepare(store, &request, project, uploads, allow_image, closed)?;
    let warning = Defaults {
        operation: Operation::Backup,
        interactive: true,
        encrypted: false,
    }
    .notice();
    let reuse = prepared.reuse(store, &request.scope)?;
    let id = (reuse.is_none() && !prepared.selected.is_empty())
        .then(|| identifier(&request, project, &prepared, warning, redaction))
        .transpose()?;
    if let Some((_, choice)) = answer.filter(|(given, _)| Some(*given) == id.as_deref()) {
        return match choice {
            "mask" => Ok(Review::Ready(Box::new(Reviewed {
                store,
                request,
                prepared,
            }))),
            "cancel" => Err(Error::Cancelled),
            "defer" => Err(Error::Paused),
            _ => Err(Error::Invalid),
        };
    }

    let positions: std::collections::HashMap<_, _> = project
        .threads
        .iter()
        .enumerate()
        .map(|(i, h)| (h.metadata["id"].as_str().expect("validated scope"), i))
        .collect();
    let mut candidates = vec![];
    let mut query_only = vec![];
    for s in prepared.selected {
        let i = positions[s.member.thread.as_str()];
        candidates.push(i);
        if reuse.as_ref().map_or(s.copy.masked > 0, |r| {
            r.query_only.contains(&s.member.thread)
        }) {
            query_only.push(i);
        }
    }
    let skipped = prepared
        .outcome
        .skipped
        .into_iter()
        .map(|(thread, reason)| (positions[thread.as_str()], reason))
        .collect();
    Ok(Review::Pending(Box::new(Preview {
        options: if id.is_some() { OPTIONS } else { &[] },
        question: if id.is_some() { QUESTION } else { "" },
        id,
        reused: reuse.map(|r| r.version),
        notice: prepared.notice,
        warning,
        candidates,
        query_only,
        skipped,
    })))
}
