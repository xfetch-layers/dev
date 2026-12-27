use xfetch_layer_api::{LayerOperation, LayerRequest};

use crate::features::layer::describe::build_description;
use crate::features::layer::post_render::apply_post_render;

#[test]
fn post_render_appends_code_and_comment_summary() {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-dev-layer-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    std::fs::write(dir.join("main.rs"), "// c\nfn main() {}\n").unwrap();

    let mut request = LayerRequest::hook(
        "dev",
        LayerOperation::PostRender,
        None,
        None,
        Some(vec!["existing".to_string()]),
    );
    request.cwd = Some(dir.to_string_lossy().to_string());
    let response = apply_post_render(&request);
    assert_eq!(
        response.lines,
        Some(vec![
            "existing".to_string(),
            "code: 1".to_string(),
            "comments: 1".to_string(),
        ])
    );

    let description = build_description();
    assert!(description.hooks.contains(&"post_render".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}
