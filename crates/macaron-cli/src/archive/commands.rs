pub fn handles(command: &str) -> bool {
    matches!(
        command,
        "backup"
            | "project archive"
            | "project unarchive"
            | "thread read"
            | "thread turns"
            | "thread items"
            | "verify"
            | "snapshot list"
            | "thread list"
            | "thread search"
            | "thread occurrences"
    )
}
