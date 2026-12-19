use axum::extract::State;
use std::sync::Arc;

use crate::core::error::AppError;
use crate::core::extractors::AppQuery;
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use super::models::{Topic, TopicQuery};

pub async fn get_topics(
    State(state): State<Arc<AppState>>,
    AppQuery(query): AppQuery<TopicQuery>,
) -> Result<ApiResponse<Vec<Topic>>, AppError> {
    let topics = state.topic_service.list_topics(&query).await?;
    Ok(ApiResponse::success(topics))
}
