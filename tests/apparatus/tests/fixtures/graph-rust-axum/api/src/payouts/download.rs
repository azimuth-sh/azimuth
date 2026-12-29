use std::convert::Infallible;

use axum::body::Body;
use axum::response::Response;
use http::Request;

pub async fn download(_request: Request<Body>) -> Result<Response, Infallible> {
    Ok(Response::new(Body::from("download")))
}
