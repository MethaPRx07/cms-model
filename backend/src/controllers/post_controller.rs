use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use std::sync::Arc;
use sqlx::PgPool;
use serde::Deserialize;

use crate::services::post_service::{PostService, PublicPostResponse};
use crate::models::post::Post;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PostQuery {
    pub lang: Option<String>,
}

pub struct PublicState {
    pub post_service: Arc<PostService>,
}

pub fn router(pool: PgPool) -> Router {
    let post_service = Arc::new(PostService::new(pool));
    let state = Arc::new(PublicState { post_service });

    Router::new()
        .route("/posts", get(get_posts))
        .route("/posts/{slug}", get(get_post))
        .with_state(state)
}

pub fn router_mock() -> Router {
    Router::new()
        .route("/posts", get(get_posts_mock))
        .route("/posts/{slug}", get(get_post_mock))
}

fn mock_public_posts(language_code: &str) -> Vec<PublicPostResponse> {
    let now = chrono::Utc::now();
    let author_id = Uuid::nil();

    let welcome = Post {
        id: 1,
        slug: "welcome".to_string(),
        post_type: "post".to_string(),
        sort_order: 0,
        meta_data: Some(serde_json::json!({"hero": true})),
        page_key: None,
        section_key: None,
        status: "published".to_string(),
        author_id,
        created_at: now,
        updated_at: now,
    };

    let about = Post {
        id: 2,
        slug: "about".to_string(),
        post_type: "page".to_string(),
        sort_order: 1,
        meta_data: Some(serde_json::json!({"layout": "simple"})),
        page_key: Some("about".to_string()),
        section_key: None,
        status: "published".to_string(),
        author_id,
        created_at: now,
        updated_at: now,
    };

    let (welcome_title, welcome_content, about_title, about_content) = if language_code == "en" {
        (
            "Welcome".to_string(),
            "This is a mocked public post.".to_string(),
            "About".to_string(),
            "About page (mock).".to_string(),
        )
    } else {
        (
            "ยินดีต้อนรับ".to_string(),
            "นี่คือโพสต์สาธารณะตัวอย่าง (mock)".to_string(),
            "เกี่ยวกับเรา".to_string(),
            "หน้าเกี่ยวกับ (mock)".to_string(),
        )
    };

    vec![
        PublicPostResponse {
            post: welcome,
            language_code: language_code.to_string(),
            title: welcome_title,
            content: welcome_content,
        },
        PublicPostResponse {
            post: about,
            language_code: language_code.to_string(),
            title: about_title,
            content: about_content,
        },
    ]
}

async fn get_posts_mock(Query(query): Query<PostQuery>) -> impl IntoResponse {
    let lang = query.lang.unwrap_or_else(|| "th".to_string());
    (StatusCode::OK, Json(mock_public_posts(&lang))).into_response()
}

async fn get_post_mock(Path(slug): Path<String>, Query(query): Query<PostQuery>) -> impl IntoResponse {
    let lang = query.lang.unwrap_or_else(|| "th".to_string());
    let posts = mock_public_posts(&lang);
    match posts.into_iter().find(|p| p.post.slug == slug) {
        Some(post) => (StatusCode::OK, Json(post)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn get_posts(
    State(state): State<Arc<PublicState>>,
    Query(query): Query<PostQuery>,
) -> impl IntoResponse {
    let lang = query.lang.unwrap_or_else(|| "th".to_string());
    match state.post_service.get_all_posts_public(&lang).await {
        Ok(posts) => (StatusCode::OK, Json(posts)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn get_post(
    State(state): State<Arc<PublicState>>,
    Path(slug): Path<String>,
    Query(query): Query<PostQuery>,
) -> impl IntoResponse {
    let lang = query.lang.unwrap_or_else(|| "th".to_string());
    match state.post_service.get_post_by_slug_public(&slug, &lang).await {
        Ok(Some(post)) => (StatusCode::OK, Json(post)).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
