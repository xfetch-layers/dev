use xfetch_layer_api::{LayerRequest, LayerResponse, write_layer_response};

pub(super) fn post_render(request: &LayerRequest) -> Result<(), String> {
    write_layer_response(&apply_post_render(request))
}

pub(super) fn apply_post_render(request: &LayerRequest) -> LayerResponse {
    let Some(mut lines) = request.lines.clone() else {
        return LayerResponse::default();
    };
    let counts = crate::features::review::lines::summary(request.cwd.as_deref());
    lines.push(format!("code: {}", counts.code));
    lines.push(format!("comments: {}", counts.comments));
    LayerResponse::lines(lines)
}
