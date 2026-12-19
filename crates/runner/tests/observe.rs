//! The runner against the local fixture: each scenario must produce its own observation.

mod fixture;

use std::time::Duration;

use req_health_domain::{
    observation::{FailureKind, Observation},
    target::{HttpMethod, Target, TargetUrl},
};
use req_health_runner::{HttpRunner, Limits};

fn target(url: &str) -> Target {
    Target {
        method: HttpMethod::Get,
        url: TargetUrl::parse(url).expect("fixture URLs are valid"),
    }
}

/// Small limits so the timeout and size cases stay fast.
fn runner() -> HttpRunner {
    HttpRunner::new(Limits {
        timeout: Duration::from_millis(300),
        max_body_bytes: 16 * 1024,
    })
    .expect("the HTTP client builds")
}

#[tokio::test]
async fn a_correct_response_is_observed_in_full() {
    let base = fixture::start().await;
    let Observation::Response(response) = runner().observe(&target(&format!("{base}/ok"))).await
    else {
        panic!("expected a response");
    };
    assert_eq!(response.status, 200);
    assert_eq!(response.body, br#"{"data":[1,2]}"#);
}

#[tokio::test]
async fn an_unexpected_status_is_still_a_response() {
    let base = fixture::start().await;
    let observation = runner()
        .observe(&target(&format!("{base}/status/503")))
        .await;
    assert!(matches!(observation, Observation::Response(response) if response.status == 503));
}

#[tokio::test]
async fn a_slow_response_times_out() {
    let base = fixture::start().await;
    let observation = runner()
        .observe(&target(&format!("{base}/slow/2000")))
        .await;
    let Observation::Failure(failure) = observation else {
        panic!("expected a failure")
    };
    assert_eq!(failure.kind, FailureKind::Timeout);
    assert!(
        failure.duration < Duration::from_secs(2),
        "the timeout must cut the wait short"
    );
}

#[tokio::test]
async fn a_body_over_the_limit_is_a_failure() {
    let base = fixture::start().await;
    let observation = runner().observe(&target(&format!("{base}/big"))).await;
    assert!(matches!(observation, Observation::Failure(f) if f.kind == FailureKind::BodyTooLarge));
}

#[tokio::test]
async fn redirects_are_not_followed() {
    let base = fixture::start().await;
    let observation = runner().observe(&target(&format!("{base}/redirect"))).await;
    assert!(matches!(observation, Observation::Response(response) if response.status == 302));
}

#[tokio::test]
async fn a_refused_connection_is_a_connection_failure() {
    // Bind and release a port so nothing listens on it.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    // The path holds words of TLS errors: the category comes from the error, not from the URL.
    let observation = runner()
        .observe(&target(&format!(
            "http://127.0.0.1:{port}/tls/certificate/handshake"
        )))
        .await;
    assert!(matches!(observation, Observation::Failure(f) if f.kind == FailureKind::Connection));
}

#[tokio::test]
async fn head_requests_have_no_body() {
    let base = fixture::start().await;
    let head = Target {
        method: HttpMethod::Head,
        ..target(&format!("{base}/ok"))
    };
    let Observation::Response(response) = runner().observe(&head).await else {
        panic!("expected a response");
    };
    assert_eq!(response.status, 200);
    assert_eq!(response.body, Vec::<u8>::new());
}
