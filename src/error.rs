use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

pub fn handle_db_error(err: sqlx::Error) -> (StatusCode, Json<Value>) {
    if let sqlx::Error::Database(db_err) = &err {
        // 1. Lỗi trùng lặp (Unique Constraint - 409 Conflict)
        if db_err.is_unique_violation() {
            let message = if let Some(constraint) = db_err.constraint() {
                match constraint {
                    "posts_slug_key" => "Đường dẫn (slug) của bài viết này đã tồn tại. Vui lòng đổi tiêu đề khác.",
                    "categories_slug_key" => "Đường dẫn (slug) của danh mục này đã tồn tại.",
                    _ => "Dữ liệu đã tồn tại trong hệ thống.",
                }
            } else {
                "Dữ liệu đã tồn tại trong hệ thống."
            };
            
            return (
                StatusCode::CONFLICT,
                Json(json!({ "status": "error", "message": message }))
            );
        }

        // 2. Lỗi khóa ngoại (Foreign Key Constraint - 400 Bad Request)
        if db_err.is_foreign_key_violation() {
            let message = if let Some(constraint) = db_err.constraint() {
                if constraint == "posts_category_id_fkey" {
                    "Danh mục bạn chọn không tồn tại hoặc đã bị xóa."
                } else {
                    "Dữ liệu liên kết không hợp lệ."
                }
            } else {
                "Dữ liệu liên kết không hợp lệ."
            };

            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "status": "error", "message": message }))
            );
        }
    }

    // 3. Các lỗi DB khác (rớt mạng, sai SQL...) -> Trả về 500
    eprintln!("🔥 Lỗi Database: {:?}", err); 
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "status": "error", "message": "Đã có lỗi hệ thống xảy ra, vui lòng thử lại sau." }))
    )
}