use sqlx::{PgPool, types::Json};
use uuid::Uuid;
use crate::models::post::Post;
use serde_json::Value;

pub struct PostRepository {
    pool: PgPool,
}

impl PostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        slug: &str,
        post_type: &str,
        sort_order: i32,
        meta_data: Option<Value>,
        page_key: Option<&str>,
        section_key: Option<&str>,
        status: &str,
        author_id: Uuid,
    ) -> Result<Post, sqlx::Error> {
        let meta_data_json = meta_data.map(Json);
        sqlx::query_as!(
            Post,
            r#"
            INSERT INTO posts (slug, post_type, sort_order, meta_data, page_key, section_key, status, author_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING id, slug, post_type, sort_order, meta_data as "meta_data: Value", page_key, section_key, status, author_id, created_at, updated_at
            "#,
            slug,
            post_type,
            sort_order,
            meta_data_json as Option<Json<Value>>,
            page_key,
            section_key,
            status,
            author_id
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn find_all(&self) -> Result<Vec<Post>, sqlx::Error> {
        sqlx::query_as!(
            Post,
            r#"SELECT id, slug, post_type, sort_order, meta_data as "meta_data: Value", page_key, section_key, status, author_id, created_at, updated_at FROM posts ORDER BY created_at DESC"#
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find_by_id(&self, id: i32) -> Result<Option<Post>, sqlx::Error> {
        sqlx::query_as!(
            Post,
            r#"SELECT id, slug, post_type, sort_order, meta_data as "meta_data: Value", page_key, section_key, status, author_id, created_at, updated_at FROM posts WHERE id = $1"#,
            id
        )
        .fetch_optional(&self.pool)
        .await
    }
    
    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Post>, sqlx::Error> {
        sqlx::query_as!(
            Post,
            r#"SELECT id, slug, post_type, sort_order, meta_data as "meta_data: Value", page_key, section_key, status, author_id, created_at, updated_at FROM posts WHERE slug = $1"#,
            slug
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn update(
        &self,
        id: i32,
        slug: &str,
        post_type: &str,
        sort_order: i32,
        meta_data: Option<Value>,
        page_key: Option<&str>,
        section_key: Option<&str>,
        status: &str,
    ) -> Result<Post, sqlx::Error> {
        let meta_data_json = meta_data.map(Json);
        sqlx::query_as!(
            Post,
            r#"
            UPDATE posts
            SET slug = $1, post_type = $2, sort_order = $3, meta_data = $4, page_key = $5, section_key = $6, status = $7, updated_at = CURRENT_TIMESTAMP
            WHERE id = $8
            RETURNING id, slug, post_type, sort_order, meta_data as "meta_data: Value", page_key, section_key, status, author_id, created_at, updated_at
            "#,
            slug,
            post_type,
            sort_order,
            meta_data_json as Option<Json<Value>>,
            page_key,
            section_key,
            status,
            id
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn delete(&self, id: i32) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!("DELETE FROM posts WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }
}
