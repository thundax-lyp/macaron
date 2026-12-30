pub(crate) const ENTRIES: &[&str] = &[
    r#"{"turnId":"kept", "item":{"type":"userMessage","id":"u","content":[{"type":"text","text":"password=ABC"}]}, "future":{"x":"literal: ABC"}}"#,
    r#"{"turnId":"kept","item":{"type":"commandExecution","command":"echo hello","commandActions":[],"cwd":".","id":"c","status":"completed","aggregatedOutput":"password=密码","future":42}}"#,
    r#"{"item":{"type":"functionCallOutput","id":"o","name":"tool","output":"password=\u0041"},"turnId":"kept"}"#,
    r#"{"item":{"id":"m","type":"contextCompaction","startedAtMs":1,"completedAtMs":2},"turnId":"kept"}"#,
    r#"{"turnId":"kept","item":{"type":"functionCallOutput","id":"r","name":"tool","output":[{"type":"input_text","text":"password=ABC"}]}}"#,
];
