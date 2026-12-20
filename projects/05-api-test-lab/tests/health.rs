use api_test_lab::app;
use axum::body::Body;
use http_body_util::BodyExt;
use http::Request;
use tower::ServiceExt;

#[tokio::test]
async fn health_mengembalikan_status_ok() {
    let response = app()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), 200);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["status"], "ok");
}
