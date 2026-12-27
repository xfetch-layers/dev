use std::path::Path;

use super::Detected;

pub(super) fn detect(root: &Path, commands: &mut Vec<Detected>) {
    if root.join("build.gradle").is_file() || root.join("build.gradle.kts").is_file() {
        commands.push(Detected {
            label: "gradle check".to_string(),
            program: "gradle".to_string(),
            args: vec!["check".into()],
        });
    }
    if root.join("pom.xml").is_file() {
        commands.push(Detected {
            label: "mvn test".to_string(),
            program: "mvn".to_string(),
            args: vec!["test".into()],
        });
    }
    if root.join("CMakeLists.txt").is_file()
        && root.join("build").join("CMakeCache.txt").is_file()
    {
        commands.push(Detected {
            label: "cmake --build build".to_string(),
            program: "cmake".to_string(),
            args: vec!["--build".into(), "build".into()],
        });
    }
}
