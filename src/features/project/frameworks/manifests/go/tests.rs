use super::*;

#[test]
fn parses_gomod() {
    let go = "module example.com/app\n\nrequire (\n  github.com/gin-gonic/gin v1.10.0\n  github.com/gin-gonic/gin/v2 v2.0.0 // indirect\n)\n";
    let deps = deps(go);
    assert!(deps.contains(&(
        "github.com/gin-gonic/gin".to_string(),
        Some("v1.10.0".to_string())
    )));
    assert!(deps.contains(&(
        "github.com/gin-gonic/gin/v2".to_string(),
        Some("v2.0.0".to_string())
    )));
}
