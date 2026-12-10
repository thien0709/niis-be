use axum::{
    Router,
    routing::{get, patch, post},
};
use std::sync::Arc;

use crate::core::state::AppState;
use crate::features::auth::handlers::{login, register};
use crate::features::categories::handlers::{
    create_category, delete_category, get_categories, update_category,
};
use crate::features::posts::handlers::{
    create_post, delete_post, edit_post, get_my_posts, get_post_by_slug, get_posts,
    get_posts_by_category,
};

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        // Auth
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        // Posts
        .route("/posts", get(get_posts).post(create_post))
        .route("/posts/me", get(get_my_posts))
        .route("/posts/slug/{slug}", get(get_post_by_slug))
        .route("/posts/{id}", patch(edit_post).delete(delete_post))
        // Categories
        .route("/categories", get(get_categories).post(create_category))
        .route(
            "/categories/{id}",
            patch(update_category).delete(delete_category),
        )
        .route("/categories/{id}/posts", get(get_posts_by_category))
}
