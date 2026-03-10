use crate::models::post::{Post, PostTranslation};
use crate::repositories::post_repository::PostRepository;
use crate::repositories::post_translation_repository::PostTranslationRepository;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use sqlx::PgPool;

#[derive(Debug, Serialize, Deserialize)]
pub struct TranslationInput {
    pub language_code: String,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePostInput {
    pub slug: String,
    pub post_type: String,
    pub sort_order: i32,
    pub meta_data: Option<Value>,
    pub page_key: Option<String>,
    pub section_key: Option<String>,
    pub status: String,
    pub translations: Vec<TranslationInput>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PostWithTranslations {
    pub post: Post,
    pub translations: Vec<PostTranslation>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PublicPostResponse {
    #[serde(flatten)]
    pub post: Post,
    pub language_code: String,
    pub title: String,
    pub content: String,
}

pub struct PostService {
    post_repo: PostRepository,
    translation_repo: PostTranslationRepository,
}

impl PostService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            post_repo: PostRepository::new(pool.clone()),
            translation_repo: PostTranslationRepository::new(pool),
        }
    }

    // --- Admin Methods ---

    pub async fn create_post(
        &self,
        input: CreatePostInput,
        author_id: Uuid,
    ) -> Result<PostWithTranslations, sqlx::Error> {
        let new_post = self
            .post_repo
            .create(
                &input.slug,
                &input.post_type,
                input.sort_order,
                input.meta_data,
                input.page_key.as_deref(),
                input.section_key.as_deref(),
                &input.status,
                author_id,
            )
            .await?;

        let mut translations = Vec::new();
        for trans in input.translations {
            let created_trans = self
                .translation_repo
                .create(new_post.id, &trans.language_code, &trans.title, &trans.content)
                .await?;
            translations.push(created_trans);
        }

        Ok(PostWithTranslations {
            post: new_post,
            translations,
        })
    }

    pub async fn get_all_posts_admin(&self) -> Result<Vec<PostWithTranslations>, sqlx::Error> {
        let posts = self.post_repo.find_all().await?;
        let mut result = Vec::new();

        for post in posts {
            let translations = self.translation_repo.find_by_post_id(post.id).await?;
            result.push(PostWithTranslations { post, translations });
        }

        Ok(result)
    }

    pub async fn get_post_by_id_admin(&self, id: i32) -> Result<Option<PostWithTranslations>, sqlx::Error> {
        let post = self.post_repo.find_by_id(id).await?;
        match post {
            Some(post) => {
                let translations = self.translation_repo.find_by_post_id(post.id).await?;
                Ok(Some(PostWithTranslations { post, translations }))
            }
            None => Ok(None),
        }
    }

    pub async fn update_post_admin(
        &self,
        id: i32,
        input: CreatePostInput,
    ) -> Result<Option<PostWithTranslations>, sqlx::Error> {
        let updated_post = self
            .post_repo
            .update(
                id,
                &input.slug,
                &input.post_type,
                input.sort_order,
                input.meta_data,
                input.page_key.as_deref(),
                input.section_key.as_deref(),
                &input.status,
            )
            .await?;

        let mut translations = Vec::new();
        for trans in input.translations {
            let upserted = self
                .translation_repo
                .upsert(updated_post.id, &trans.language_code, &trans.title, &trans.content)
                .await?;
            translations.push(upserted);
        }
        
        Ok(Some(PostWithTranslations { post: updated_post, translations }))
    }

    pub async fn delete_post_admin(&self, id: i32) -> Result<bool, sqlx::Error> {
        let rows = self.post_repo.delete(id).await?;
        Ok(rows > 0)
    }

    // --- Public Methods ---

    pub async fn get_post_by_slug_public(
        &self,
        slug: &str,
        language_code: &str,
    ) -> Result<Option<PublicPostResponse>, sqlx::Error> {
        let post = self.post_repo.find_by_slug(slug).await?;
        
        if let Some(post) = post {
            if post.status != "published" {
                return Ok(None);
            }
            let translation = self.translation_repo.find_by_post_id_and_lang(post.id, language_code).await?;
            
            if let Some(trans) = translation {
                return Ok(Some(PublicPostResponse {
                    post,
                    language_code: trans.language_code,
                    title: trans.title,
                    content: trans.content,
                }));
            }
        }
        
        Ok(None)
    }

    // Simple get all public posts wrapper
    pub async fn get_all_posts_public(
        &self,
        language_code: &str,
    ) -> Result<Vec<PublicPostResponse>, sqlx::Error> {
        let posts = self.post_repo.find_all().await?;
        let mut result = Vec::new();

        for post in posts {
            if post.status == "published" {
                let translation = self.translation_repo.find_by_post_id_and_lang(post.id, language_code).await?;
                if let Some(trans) = translation {
                    result.push(PublicPostResponse {
                        post,
                        language_code: trans.language_code,
                        title: trans.title,
                        content: trans.content,
                    });
                }
            }
        }

        Ok(result)
    }
}
