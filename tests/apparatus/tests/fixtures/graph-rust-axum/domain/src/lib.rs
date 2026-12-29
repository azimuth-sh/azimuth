use axum::routing::get;
use axum::Router;

pub fn schedule_routes() -> Router {
    Router::new().route("/today", get(today))
}

pub async fn today() -> &'static str {
    "today"
}
