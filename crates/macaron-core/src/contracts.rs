//! Core boundary types. Adapters receive only their own identifier domain.
//! Errors contain sanitized user guidance, never raw RPC or storage diagnostics.

use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LogicalThreadId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NativeThreadId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Revision {
    pub logical_thread_id: LogicalThreadId,
    pub source_revision: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub operation_id: String,
    pub revision: Revision,
    pub target_thread_id: Option<NativeThreadId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Backup,
    Restore,
    Sync,
}

impl FromStr for Action {
    type Err = Failure;
    fn from_str(value: &str) -> Result<Self, Failure> {
        match value {
            "backup" => Ok(Self::Backup),
            "restore" => Ok(Self::Restore),
            "sync" => Ok(Self::Sync),
            _ => Err(Failure::Rejected("不支持该操作，请检查任务类型。".into())),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub action: Action,
    /// Explicit selection only. Empty never means all.
    pub selected: Vec<Item>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextStatus {
    #[default]
    NotRequested,
    Preparing,
    Prepared,
    Unknown,
    Blocked,
}

/// None means unobserved. A write acknowledgement proves none of these facts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verification {
    pub archive_verified: Option<bool>,
    pub context_status: ContextStatus,
    pub listed: Option<bool>,
    pub opened: Option<bool>,
    pub context_verified: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No effect. Correct the input or authorization before a new attempt.
    Rejected(String),
    /// Confirmed failure. Recheck preconditions before deciding to retry.
    Failed(String),
    /// Freeze this attempt and reconcile by operation ID. Never replay a write.
    Unknown(String),
}

impl Failure {
    pub fn error(&self) -> &str {
        match self {
            Self::Rejected(s) | Self::Failed(s) | Self::Unknown(s) => s,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Success,
    Partial(Failure),
    Unfinished(Failure),
}

impl Outcome {
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Success => None,
            Self::Partial(e) | Self::Unfinished(e) => Some(e.error()),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ItemResult {
    pub item: Item,
    pub verification: Verification,
    pub outcome: Outcome,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TaskResult(pub Vec<ItemResult>);

#[derive(Debug, PartialEq, Eq)]
pub enum Completion {
    Success,
    Partial,
    Rejected,
    Failed,
    Unknown,
}

impl TaskResult {
    /// Uncertainty takes precedence. Individual confirmed effects remain visible.
    pub fn completion(&self) -> Completion {
        use Outcome::*;
        let mut successes = 0;
        let mut partial = false;
        let mut failed = false;
        for result in &self.0 {
            match &result.outcome {
                Partial(Failure::Unknown(_)) | Unfinished(Failure::Unknown(_)) => {
                    return Completion::Unknown
                }
                Success => successes += 1,
                Partial(_) => partial = true,
                Unfinished(Failure::Failed(_)) => failed = true,
                Unfinished(Failure::Rejected(_)) => {}
            }
        }
        if successes > 0 && successes == self.0.len() {
            Completion::Success
        } else if partial || successes > 0 {
            Completion::Partial
        } else if failed {
            Completion::Failed
        } else {
            Completion::Rejected
        }
    }
}

/// Read without resuming. Inject only into a fresh, exclusive target through
/// negotiated official RPC. Implementations must not retry writes internally.
pub trait Provider {
    type Content;
    fn read(&self, target: &NativeThreadId) -> Result<Self::Content, Failure>;
    fn inject(&mut self, target: &NativeThreadId, content: &Self::Content) -> Result<(), Failure>;
}

/// Reads have no side effects. Publish only the specified revision once.
/// No implicit overwrite, deletion or retry on ambiguous acknowledgement.
pub trait Storage {
    type Content;
    fn read(&self, revision: &Revision) -> Result<Self::Content, Failure>;
    fn publish(&mut self, revision: &Revision, content: &Self::Content) -> Result<(), Failure>;
}

/// One in-memory write attempt. Retain it for the operation's lifetime.
/// Repeated calls return the original receipt, including an unknown outcome.
/// Cross-process recovery requires a durable operation record outside this type.
#[derive(Default)]
pub struct WriteAttempt(Option<Result<(), Failure>>);

impl WriteAttempt {
    pub fn run(&mut self, write: impl FnOnce() -> Result<(), Failure>) -> Result<(), Failure> {
        if let Some(receipt) = &self.0 {
            return receipt.clone();
        }
        self.0 = Some(Err(Failure::Unknown("写入中断，请核实原操作。".into())));
        let receipt = write();
        self.0 = Some(receipt.clone());
        receipt
    }
}
