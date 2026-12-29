use axum::routing::get;
use axum::Router;

pub mod check;

pub fn routes() -> Router {
    Router::new().route("/api/health", get(check::check))
}
