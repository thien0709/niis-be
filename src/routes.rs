use axum::{
    Router,
    routing::{get, patch, post},
};
use std::sync::Arc;

use crate::core::state::AppState;
use crate::features::auth::handlers::{get_me, get_public_profile, login, register, update_me};
use crate::features::categories::handlers::{
    create_category, delete_category, get_categories, update_category,
};
use crate::features::comments::handlers::{
    create_comment, delete_comment, get_comment_replies, get_post_comments, update_comment,
};
use crate::features::posts::handlers::{
    create_post, delete_post, edit_post, get_my_posts, get_post_by_slug, get_posts,
    get_posts_by_category, get_posts_by_username, get_saved_posts, like_post, save_post,
    unlike_post, unsave_post,
};
use crate::features::topics::handlers::get_topics;

pub fn api_router() -> Router<Arc<AppState>> {
    Router::new()
        // Auth & Users
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/me", get(get_me).patch(update_me))
        .route("/users/{username}", get(get_public_profile))
        .route("/users/{username}/posts", get(get_posts_by_username))
        // Posts
        .route("/posts", get(get_posts).post(create_post))
        .route("/posts/me", get(get_my_posts))
        .route("/posts/saved", get(get_saved_posts))
        .route("/posts/slug/{slug}", get(get_post_by_slug))
        .route("/posts/{id}", patch(edit_post).delete(delete_post))
        .route("/posts/{id}/like", post(like_post).delete(unlike_post))
        .route("/posts/{id}/save", post(save_post).delete(unsave_post))
        // Comments (Reddit-style nested tree)
        .route(
            "/posts/{id}/comments",
            get(get_post_comments).post(create_comment),
        )
        .route("/comments/{id}/replies", get(get_comment_replies))
        .route(
            "/comments/{id}",
            patch(update_comment).delete(delete_comment),
        )
        // Categories & Topics
        .route("/categories", get(get_categories).post(create_category))
        .route(
            "/categories/{id}",
            patch(update_category).delete(delete_category),
        )
        .route("/categories/{id}/posts", get(get_posts_by_category))
        .route("/topics", get(get_topics))
}
