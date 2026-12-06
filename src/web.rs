use askama::Template;
use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use sqlx::SqlitePool;

#[derive(Template)]
#[template(path = "index.html")]
struct Index {
    version: &'static str,
}

pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/healthz", get(health))
        .route("/assets/app.css", get(css))
        .route("/assets/theme.js", get(theme))
        .with_state(pool)
}

async fn home() -> Response {
    match (Index { version: env!("CARGO_PKG_VERSION") }).render() {
        Ok(html) => Html(html).into_response(),
        Err(error) => {
            tracing::error!(%error, "Template rendering failed");
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal error").into_response()
        }
    }
}

async fn health(State(pool): State<SqlitePool>) -> Response {
    match sqlx::query_scalar::<_, i64>("SELECT 1").fetch_one(&pool).await {
        Ok(1) => (StatusCode::OK, "ok").into_response(),
        _ => (StatusCode::SERVICE_UNAVAILABLE, "unavailable").into_response(),
    }
}

async fn css() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], include_str!("../assets/app.css"))
}

async fn theme() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../assets/theme.js"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::{to_bytes, Body}, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn home_renders() {
        let app = router(crate::db::test_pool().await);
        let response = app.oneshot(Request::builder().uri("/").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 100_000).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        assert!(html.contains("A place for every list."));
        assert!(html.contains("theme-select"));
    }

    #[tokio::test]
    async fn health_reports_database() {
        let app = router(crate::db::test_pool().await);
        let response = app.oneshot(Request::builder().uri("/healthz").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn themes_are_served() {
        let app = router(crate::db::test_pool().await);
        let response = app.oneshot(Request::builder().uri("/assets/app.css").body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 100_000).await.unwrap();
        assert!(String::from_utf8(body.to_vec()).unwrap().contains("prefers-color-scheme"));
    }
}
