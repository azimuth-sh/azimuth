use std::convert::Infallible;

use axum::body::Body;
use axum::response::Response;
use http::Request;

pub async fn export(_request: Request<Body>) -> Result<Response, Infallible> {
    Ok(Response::new(Body::from("export")))
}
