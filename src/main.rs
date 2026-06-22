use axum::{Router, routing::get};
use axum_response::handler;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9527").await?;
    let app = Router::new().route("/", get(handler::post_list));
    axum::serve(listener, app).await?;
    Ok(())
}
