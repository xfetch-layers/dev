use std::path::Path;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
    if root.join("go.mod").is_file() {
        commands.push(Detected {
            label: "gofmt".to_string(),
            program: "gofmt".to_string(),
            args: vec!["-l".into(), ".".into()],
        });
        commands.push(Detected {
            label: "go vet".to_string(),
            program: "go".to_string(),
            args: vec!["vet".into(), "./...".into()],
        });
        commands.push(Detected {
            label: "go test".to_string(),
            program: "go".to_string(),
            args: vec!["test".into(), "./...".into()],
        });
    }
}
