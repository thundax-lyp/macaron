use macaron_runtime::{
    objects::ObjectRef,
    risk::{scan, Category::Password, Input, Source},
};
#[test]
fn simulated_cancel() {
    let root = std::env::temp_dir().join(format!("macaron-b05-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let target = root.join("target");
    let baseline = root.join("baseline");
    std::fs::write(&target, b"old").unwrap();
    std::fs::write(&baseline, b"base").unwrap();
    let preview = |cancel: bool| {
        const SAMPLE: &[u8] = b"password=synthetic";
        let result = scan(&[Input::Authorized {
            display: true,
            source: Source::Text(&ObjectRef::seal(SAMPLE), SAMPLE),
        }]);
        if !cancel {
            std::fs::write(&target, b"new").unwrap();
            std::fs::write(&baseline, b"advanced").unwrap();
        }
        result
    };
    {
        assert_eq!(preview(true).counts[&Password], 1);
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert_eq!(std::fs::read(&baseline).unwrap(), b"base");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
    }
    preview(false);
    assert_eq!(std::fs::read(&baseline).unwrap(), b"advanced");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn archived_risk_counts_portable_fields_and_tool_output_once() {
    use macaron_runtime::{
        objects::Record,
        risk::{Gap, Summary},
    };
    use serde_json::json;
    let rows = [
        json!({"type":"userMessage","content":[{"type":"text","text":"password=synthetic"},{"type":"image"}]}),
        json!({"type":"commandExecution","command":"print","aggregatedOutput":"password=synthetic"}),
        json!({"type":"agentMessage","text":"password=synthetic"})
    ].map(|item| Record{event:json!({"turnId":"turn","item":item}),assets:vec![]});
    let report = Summary::archived(&json!({"project":{"title":"password=synthetic"}}), &rows);
    assert_eq!(report.counts[&Password], 4);
    assert_eq!(report.unchecked[&Gap::NonText], 1);
    assert!(report.affected.is_empty());
}
