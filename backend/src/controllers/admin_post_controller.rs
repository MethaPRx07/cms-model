use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use std::sync::Arc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::services::post_service::{PostService, CreatePostInput, PostWithTranslations};
use crate::models::post::{Post, PostTranslation};

pub struct AdminState {
    pub post_service: Arc<PostService>,
}

pub fn router(pool: PgPool) -> Router {
    let post_service = Arc::new(PostService::new(pool));
    let state = Arc::new(AdminState { post_service });

    Router::new()
        .route("/posts", get(get_posts).post(create_post))
        .route("/posts/{id}", get(get_post).put(update_post).delete(delete_post))
        .with_state(state)
}

pub fn router_mock() -> Router {
    Router::new()
        .route("/posts", get(get_posts_mock))
        .route("/posts/{id}", get(get_post_mock))
}

fn mock_posts() -> Vec<PostWithTranslations> {
    let now = chrono::Utc::now();
    vec![
        PostWithTranslations {
            post: Post {
                id: 1,
                slug: "welcome".to_string(),
                post_type: "post".to_string(),
                sort_order: 0,
                meta_data: Some(serde_json::json!({"hero": true})),
                page_key: None,
                section_key: None,
                status: "published".to_string(),
                author_id: Uuid::nil(),
                created_at: now,
                updated_at: now,
            },
            translations: vec![
                PostTranslation {
                    id: 1,
                    post_id: 1,
                    language_code: "th".to_string(),
                    title: "ยินดีต้อนรับ".to_string(),
                    content: "นี่คือโพสต์ตัวอย่าง (mock)".to_string(),
                },
                PostTranslation {
                    id: 2,
                    post_id: 1,
                    language_code: "en".to_string(),
                    title: "Welcome".to_string(),
                    content: "This is a mocked post.".to_string(),
                },
            ],
        },
        PostWithTranslations {
            post: Post {
                id: 2,
                slug: "about".to_string(),
                post_type: "page".to_string(),
                sort_order: 1,
                meta_data: Some(serde_json::json!({"layout": "simple"})),
                page_key: Some("about".to_string()),
                section_key: None,
                status: "draft".to_string(),
                author_id: Uuid::nil(),
                created_at: now,
                updated_at: now,
            },
            translations: vec![
                PostTranslation {
                    id: 3,
                    post_id: 2,
                    language_code: "th".to_string(),
                    title: "เกี่ยวกับเรา".to_string(),
                    content: "หน้าเกี่ยวกับ (mock)".to_string(),
                },
                PostTranslation {
                    id: 4,
                    post_id: 2,
                    language_code: "en".to_string(),
                    title: "About".to_string(),
                    content: "About page (mock).".to_string(),
                },
            ],
        },
    ]
}

async fn get_posts_mock() -> impl IntoResponse {
    (StatusCode::OK, Json(mock_posts())).into_response()
}

async fn get_post_mock(Path(id): Path<i32>) -> impl IntoResponse {
    let posts = mock_posts();
    match posts.into_iter().find(|p| p.post.id == id) {
        Some(post) => (StatusCode::OK, Json(post)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn get_posts(State(state): State<Arc<AdminState>>) -> impl IntoResponse {
    match state.post_service.get_all_posts_admin().await {
        Ok(posts) => (StatusCode::OK, Json(posts)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn create_post(
    State(state): State<Arc<AdminState>>,
    Json(input): Json<CreatePostInput>,
) -> impl IntoResponse {
    // In a real app, author_id would come from the JWT claims.
    // For now, we'll use a placeholder or the default admin ID.
    let author_id = Uuid::nil(); 
    
    match state.post_service.create_post(input, author_id).await {
        Ok(post) => (StatusCode::CREATED, Json(post)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn get_post(
    State(state): State<Arc<AdminState>>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    match state.post_service.get_post_by_id_admin(id).await {
        Ok(Some(post)) => (StatusCode::OK, Json(post)).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn update_post(
    State(state): State<Arc<AdminState>>,
    Path(id): Path<i32>,
    Json(input): Json<CreatePostInput>,
) -> impl IntoResponse {
    match state.post_service.update_post_admin(id, input).await {
        Ok(Some(post)) => (StatusCode::OK, Json(post)).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn delete_post(
    State(state): State<Arc<AdminState>>,
    Path(id): Path<i32>,
) -> impl IntoResponse {
    match state.post_service.delete_post_admin(id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
