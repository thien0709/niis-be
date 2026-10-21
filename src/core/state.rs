use crate::features::auth::service::AuthService;
use crate::features::categories::service::CategoryService;
use crate::features::posts::service::PostService;

#[derive(Clone)]
pub struct AppConfig {
    pub jwt_secret: String,
}

pub struct AppState {
    pub config: AppConfig,
    pub category_service: CategoryService,
    pub post_service: PostService,
    pub auth_service: AuthService,
}