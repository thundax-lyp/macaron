use macaron_core::contracts::*;
use std::collections::HashMap;

fn sample(id: &str) -> Item {
    Item {
        operation_id: format!("op-{id}"),
        revision: Revision {
            logical_thread_id: LogicalThreadId(format!("logical-{id}")),
            source_revision: "v1".into(),
        },
        target_thread_id: Some(NativeThreadId(format!("native-{id}"))),
    }
}

#[derive(Default)]
struct Archive {
    data: HashMap<Revision, String>,
    writes: usize,
}

impl Storage for Archive {
    type Content = String;
    fn read(&self, key: &Revision) -> Result<String, Failure> {
        self.data
            .get(key)
            .cloned()
            .ok_or_else(|| Failure::Rejected("缺少版本，请检查选择。".into()))
    }
    fn publish(&mut self, key: &Revision, data: &String) -> Result<(), Failure> {
        if self.data.contains_key(key) {
            return Err(Failure::Rejected("已有版本，请重新选择。".into()));
        }
        self.writes += 1;
        self.data.insert(key.clone(), data.clone());
        Ok(())
    }
}

#[derive(Default)]
struct Host {
    data: HashMap<NativeThreadId, String>,
    calls: Vec<NativeThreadId>,
    lose_receipt: bool,
}

impl Provider for Host {
    type Content = String;
    fn read(&self, id: &NativeThreadId) -> Result<String, Failure> {
        self.data
            .get(id)
            .cloned()
            .ok_or_else(|| Failure::Failed("未读到目标，请核实。".into()))
    }
    fn inject(&mut self, id: &NativeThreadId, data: &String) -> Result<(), Failure> {
        self.calls.push(id.clone());
        if self.data.contains_key(id) {
            return Err(Failure::Rejected("目标已使用，请检查映射。".into()));
        }
        self.data.insert(id.clone(), data.clone());
        if self.lose_receipt {
            return Err(Failure::Unknown("回执丢失，请核实原操作。".into()));
        }
        Ok(())
    }
}

// Synthetic caller only. One attempt per selected operation and exclusive target.
fn restore(
    task: &Task,
    attempts: &mut HashMap<String, WriteAttempt>,
    store: &dyn Storage<Content = String>,
    host: &mut dyn Provider<Content = String>,
) -> TaskResult {
    assert_eq!(task.action, Action::Restore);
    let mut results = vec![];
    for item in &task.selected {
        let mut verification = Verification::default();
        let result = attempts
            .entry(item.operation_id.clone())
            .or_default()
            .run(|| {
                let id = item
                    .target_thread_id
                    .as_ref()
                    .ok_or_else(|| Failure::Rejected("缺少目标，请先准备。".into()))?;
                host.inject(id, &store.read(&item.revision)?)
            });
        let outcome = match result {
            Ok(()) => Outcome::Success,
            Err(e) => {
                verification.context_status = if matches!(e, Failure::Unknown(_)) {
                    ContextStatus::Unknown
                } else {
                    ContextStatus::Blocked
                };
                Outcome::Unfinished(e)
            }
        };
        results.push(ItemResult {
            item: item.clone(),
            verification,
            outcome,
        });
    }
    TaskResult(results)
}

#[test]
fn strict_input_and_empty_selection() {
    assert_eq!("backup".parse(), Ok(Action::Backup));
    assert_eq!("sync".parse(), Ok(Action::Sync));
    assert!(matches!(
        "future".parse::<Action>(),
        Err(Failure::Rejected(_))
    ));
    assert_eq!(TaskResult(vec![]).completion(), Completion::Rejected);
}

#[test]
fn mixed_selection_repeated_with_independent_readback() {
    let selected = sample("a");
    let protected = sample("b");
    let mut missing = sample("c");
    missing.target_thread_id = None;
    let mut store = Archive::default();
    let mut host = Host::default();
    let untouched = protected.target_thread_id.unwrap();
    host.data.insert(untouched.clone(), "keep".into());
    store.publish(&protected.revision, &"old".into()).unwrap();
    assert!(store
        .publish(&protected.revision, &"replace".into())
        .is_err());
    let mut publish = WriteAttempt::default();
    let mut attempts = HashMap::new();
    let task = Task {
        action: "restore".parse().unwrap(),
        selected: vec![selected.clone(), missing.clone()],
    };
    for _ in 0..2 {
        publish
            .run(|| store.publish(&selected.revision, &"new".into()))
            .unwrap();
        let result = restore(&task, &mut attempts, &store, &mut host);
        assert_eq!(result.completion(), Completion::Partial);
        assert_eq!(result.0.len(), 2);
        assert_eq!(result.0[0].item, selected);
        assert_eq!(result.0[0].outcome, Outcome::Success);
        assert_eq!(result.0[1].item, missing);
        assert_eq!(result.0[1].outcome.error(), Some("缺少目标，请先准备。"));
        assert_eq!(
            result.0[1].verification.context_status,
            ContextStatus::Blocked
        );
        let target = selected.target_thread_id.as_ref().unwrap();
        assert_eq!(host.calls, std::slice::from_ref(target));
        assert_eq!(host.read(target).unwrap(), "new");
        assert_eq!(host.read(&untouched).unwrap(), "keep");
        assert_eq!(store.writes, 2);
        assert_eq!(store.read(&selected.revision).unwrap(), "new");
        assert_eq!(store.read(&protected.revision).unwrap(), "old");
    }
}

#[test]
fn replace_adapters_independently_and_freeze_unknown() {
    let item = sample("a");
    let id = item.target_thread_id.clone().unwrap();
    let task = Task {
        action: Action::Restore,
        selected: vec![item.clone()],
    };
    let mut host = Host::default();
    let rejected = restore(&task, &mut HashMap::new(), &Archive::default(), &mut host);
    assert_eq!(rejected.completion(), Completion::Rejected);
    assert_eq!(
        rejected.0[0].outcome.error(),
        Some("缺少版本，请检查选择。")
    );
    assert!(host.calls.is_empty());
    let mut store = Archive::default();
    store.publish(&item.revision, &"payload".into()).unwrap();
    assert_eq!(
        restore(&task, &mut HashMap::new(), &store, &mut host).completion(),
        Completion::Success
    );
    let mut other = Host {
        lose_receipt: true,
        ..Host::default()
    };
    let mut attempts = HashMap::new();
    for _ in 0..2 {
        let result = restore(&task, &mut attempts, &store, &mut other);
        assert_eq!(result.completion(), Completion::Unknown);
        assert_eq!(
            result.0[0].outcome.error(),
            Some("回执丢失，请核实原操作。")
        );
        assert_eq!(
            result.0[0].verification,
            Verification {
                context_status: ContextStatus::Unknown,
                ..Default::default()
            }
        );
        assert_eq!(other.read(&id).unwrap(), "payload");
        assert_eq!(other.calls.len(), 1);
    }
}

#[test]
fn verified_archive_survives_context_failure() {
    let result = TaskResult(vec![ItemResult {
        item: sample("a"),
        outcome: Outcome::Partial(Failure::Failed("续聊失败，请核实上下文。".into())),
        verification: Verification {
            archive_verified: Some(true),
            context_status: ContextStatus::Prepared,
            listed: Some(false),
            opened: None,
            context_verified: Some(false),
        },
    }]);
    assert_eq!(result.completion(), Completion::Partial);
    assert_eq!(result.0[0].verification.archive_verified, Some(true));
}
