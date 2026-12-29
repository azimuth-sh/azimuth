use axum::routing::post;
use axum::Router;

pub mod refund;

pub fn routes() -> Router {
    Router::new().route("/{id}/refund", post(refund::refund))
}
