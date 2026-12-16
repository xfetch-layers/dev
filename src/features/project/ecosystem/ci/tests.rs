use super::*;

#[test]
fn parses_workflow_triggers() {
    let text = "name: CI\non:\n  push:\n  pull_request:\n  workflow_dispatch:\njobs:\n";
    assert_eq!(
        parse_triggers(text),
        vec!["push", "pull_request", "workflow_dispatch"]
    );
}
