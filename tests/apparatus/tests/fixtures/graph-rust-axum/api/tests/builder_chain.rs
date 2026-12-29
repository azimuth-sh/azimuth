use axum::body::Body;
use http::Request;
use tower::ServiceExt;

#[tokio::test]
async fn a_payout_is_created() {
    let request = Request::builder()
        .method("POST")
        .uri("/api/payouts")
        .body(Body::empty())
        .unwrap();
    let response = api::app().oneshot(request).await.unwrap();
    assert!(response.status().is_success());
}
