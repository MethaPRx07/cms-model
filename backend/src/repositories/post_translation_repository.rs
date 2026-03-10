use sqlx::PgPool;
use crate::models::post::PostTranslation;

pub struct PostTranslationRepository {
    pool: PgPool,
}

impl PostTranslationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        post_id: i32,
        language_code: &str,
        title: &str,
        content: &str,
    ) -> Result<PostTranslation, sqlx::Error> {
        sqlx::query_as!(
            PostTranslation,
            r#"
            INSERT INTO post_translations (post_id, language_code, title, content)
            VALUES ($1, $2, $3, $4)
            RETURNING id, post_id, language_code, title, content
            "#,
            post_id,
            language_code,
            title,
            content
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn find_by_post_id(&self, post_id: i32) -> Result<Vec<PostTranslation>, sqlx::Error> {
        sqlx::query_as!(
            PostTranslation,
            "SELECT id, post_id, language_code, title, content FROM post_translations WHERE post_id = $1",
            post_id
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find_by_post_id_and_lang(
        &self,
        post_id: i32,
        language_code: &str,
    ) -> Result<Option<PostTranslation>, sqlx::Error> {
        sqlx::query_as!(
            PostTranslation,
            "SELECT id, post_id, language_code, title, content FROM post_translations WHERE post_id = $1 AND language_code = $2",
            post_id,
            language_code
        )
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn upsert(
        &self,
        post_id: i32,
        language_code: &str,
        title: &str,
        content: &str,
    ) -> Result<PostTranslation, sqlx::Error> {
        sqlx::query_as!(
            PostTranslation,
            r#"
            INSERT INTO post_translations (post_id, language_code, title, content)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (post_id, language_code) 
            DO UPDATE SET title = EXCLUDED.title, content = EXCLUDED.content
            RETURNING id, post_id, language_code, title, content
            "#,
            post_id,
            language_code,
            title,
            content
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn delete_by_post_id(&self, post_id: i32) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!("DELETE FROM post_translations WHERE post_id = $1", post_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }
}
