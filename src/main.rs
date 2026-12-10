use axum::http::{HeaderValue, Method, header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE}};
use axum::Router;
use axum::routing::{get, patch, post};
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

mod core;
mod features;
mod utils;

use features::auth::handlers::{login, register};
use features::categories::handlers::{
    create_category, delete_category, get_categories, update_category,
};
use features::posts::handlers::{
    create_post, delete_post, edit_post, get_post_by_slug, get_posts, get_posts_by_category,
};

use crate::features::categories::create_category_service;
use crate::features::posts::create_post_service;
use crate::features::auth::create_auth_service;
use crate::core::state::{AppState, AppConfig};

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    // Load configuration from environment variables
    let config = AppConfig {
        jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
    };
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    tracing::info!("Connected to database");

    let app_state = Arc::new(AppState {
        config,
        category_service: create_category_service(&pool),
        post_service: create_post_service(&pool),
        auth_service: create_auth_service(&pool),
    });
    let api_routes = Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/posts", get(get_posts).post(create_post))
        .route("/posts/slug/{slug}", get(get_post_by_slug))
        .route("/posts/{id}", patch(edit_post).delete(delete_post))
        .route("/categories", get(get_categories).post(create_category))
        .route(
            "/categories/{id}",
            patch(update_category).delete(delete_category),
        )
        .route("/categories/{id}/posts", get(get_posts_by_category));

    let cors_origins: Vec<HeaderValue> = env::var("CORS_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000".to_string())
        .split(',')
        .filter_map(|origin| origin.trim().parse::<HeaderValue>().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(cors_origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE, ACCEPT])
        .allow_credentials(true);

    let app = Router::new()
        .nest("/api/v1", api_routes)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("Server running on http://localhost:8080");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
