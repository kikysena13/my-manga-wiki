use axum::{Router, routing::get};
use sqlx::MySqlPool;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::routes;

pub fn create_app(db: MySqlPool) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(routes::health))
        .route("/api/articles", get(routes::articles))
        .route("/api/articles/random", get(routes::random_article))
        .route("/api/articles/{*slug}", get(routes::article_detail))
        .route("/api/search", get(routes::search))
        .route("/api/categories", get(routes::categories))
        .route("/api/tags", get(routes::tags))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(db)
}
