use crate::entries::ENTRIES;
use serde_json::Value;
#[test]
fn display_only_verified_items() {
    use macaron_runtime::query::{fragment, project_record};
    for (i, entry) in ENTRIES.iter().enumerate() {
        let mut record = macaron_runtime::objects::Record {
            event: serde_json::from_str(entry).unwrap(),
            assets: vec![],
        };
        let projection = project_record("a", &mut record);
        if i < 2 {
            // Unknown fields survive storage but cannot silently enter display.
            assert!(projection.is_none());
        } else {
            projection.unwrap();
            let (row, next) = fragment((i, &record), 0).unwrap();
            assert_eq!(next, 0);
            assert_eq!(
                serde_json::from_str::<Value>(row["content"].as_str().unwrap()).unwrap(),
                record.event["item"]
            );
        }
    }
}
