use crate::{Result, model, resp};

pub async fn post_list() -> Result<resp::JsonResponse<Vec<model::Post>>> {
    let posts = vec![
        model::Post::new("Hello, 世界", "你好，World"),
        model::Post::new("Hello, Rust", "你好，Rust"),
        model::Post::new("Hello, Axum", "你好，Axum"),
    ];
    Ok(resp::JsonResponse::ok(posts))
}
