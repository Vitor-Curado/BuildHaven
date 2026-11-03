use crate::models::{NewPost, Post, PostTagRow, PostWithTags, Tag, UpdatePost, User};
use std::collections::HashMap;
use slug::slugify;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_post(pool: &PgPool, new_post: &NewPost) -> Result<Post, sqlx::Error> {
    let id = Uuid::now_v7();
    let slug = slugify(&new_post.title);

    let post = sqlx::query_file_as!(
        Post,
        "sql/queries/posts/create_post.sql",
        id,
        new_post.title,
        new_post.seo_title,
        new_post.meta_description,
        slug,
        new_post.content
    )
    .fetch_one(pool)
    .await?;

    Ok(post)
}

pub async fn get_all_posts(pool: &PgPool) -> Result<Vec<Post>, sqlx::Error> {
    sqlx::query_file_as!(Post, "sql/queries/posts/get_all_posts.sql")
        .fetch_all(pool)
        .await
}

pub async fn get_published_posts(pool: &PgPool) -> Result<Vec<Post>, sqlx::Error> {
    sqlx::query_file_as!(Post, "sql/queries/posts/get_published_posts.sql", "published")
        .fetch_all(pool)
        .await
}

pub async fn get_published_posts_with_tags(
    pool: &PgPool,
) -> Result<Vec<PostWithTags>, sqlx::Error> {
    let rows = sqlx::query_file_as!(
        PostTagRow,
        "sql/queries/posts/get_published_posts_with_tags.sql",
        "published"
    )
    .fetch_all(pool)
    .await?;

    let mut posts: Vec<PostWithTags> = Vec::new();
    let mut post_indices: HashMap<uuid::Uuid, usize> = HashMap::new();

    for row in rows {
        // Find the post we've already created, or create it.
        let index = match post_indices.get(&row.id).copied() {
            Some(index) => index,

            None => {
                let index = posts.len();

                posts.push(PostWithTags {
                    post: Post {
                        id: row.id,
                        title: row.title,
                        seo_title: row.seo_title,
                        meta_description: row.meta_description,
                        slug: row.slug,
                        content: row.content,
                        status: row.status,
                        views: row.views,
                        published_at: row.published_at,
                        created_at: row.created_at,
                        updated_at: row.updated_at,
                    },
                    tags: Vec::new(),
                });

                post_indices.insert(row.id, index);
                index
            }
        };

        // LEFT JOIN means a post may not have a tag.
        if let (
            Some(id),
            Some(name),
            Some(slug),
            Some(created_at),
            Some(colour),
            Some(published),
        ) = (
            row.tag_id,
            row.tag_name,
            row.tag_slug,
            row.tag_created_at,
            row.tag_colour,
            row.tag_published,
        ) {
            posts[index].tags.push(Tag {
                id,
                name,
                slug,
                created_at,
                colour,
                published,
            });
        }
    }

    Ok(posts)
}

pub async fn get_posts_paginated(
    pool: &PgPool,
    limit: i64,
    offset: i64,
) -> Result<Vec<Post>, sqlx::Error> {
    sqlx::query_file_as!(Post, "sql/queries/posts/get_posts_paginated.sql", limit, offset)
        .fetch_all(pool)
        .await
}

pub async fn get_post_by_id(pool: &PgPool, post_id: Uuid) -> Result<Option<Post>, sqlx::Error> {
    let post = sqlx::query_file_as!(Post, "sql/queries/posts/get_post_by_id.sql", post_id)
        .fetch_optional(pool)
        .await?;

    Ok(post)
}

pub async fn get_posts_by_slug(pool: &PgPool, slug: String) -> Result<Option<Post>, sqlx::Error> {
    let post = sqlx::query_file_as!(Post, "sql/queries/posts/get_posts_by_slug.sql", slug)
        .fetch_optional(pool)
        .await?;

    Ok(post)
}

pub async fn update_post(
    pool: &PgPool,
    post_id: Uuid,
    update: &UpdatePost,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!(
        "sql/queries/posts/update_post.sql",
        post_id,
        update.title,
        update.seo_title,
        update.meta_description,
        update.content
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn delete_post(pool: &PgPool, post_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("sql/queries/posts/delete_post.sql", post_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn publish_post(pool: &PgPool, post_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("sql/queries/posts/publish_post.sql", post_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn unpublish_post(pool: &PgPool, post_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("sql/queries/posts/unpublish_post.sql", post_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn increment_post_views(pool: &PgPool, post_id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query_file!("sql/queries/posts/increment_post_views.sql", post_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

// *** User-related stuff ***

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_file_as!(User, "sql/queries/users/find_user_by_email.sql", email,)
        .fetch_optional(pool)
        .await?;

    Ok(user)
}

pub async fn find_user_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_file_as!(User, "sql/queries/users/find_user_by_id.sql", user_id)
        .fetch_optional(pool)
        .await?;

    Ok(user)
}

// *** Tag-related stuff ***

pub async fn get_all_tags(pool: &PgPool) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_file_as!(Tag, "sql/queries/tags/get_all_tags.sql")
        .fetch_all(pool)
        .await
}

pub async fn get_tag_by_slug(pool: &PgPool, slug: &str) -> Result<Option<Tag>, sqlx::Error> {
    sqlx::query_file_as!(Tag, "sql/queries/tags/get_tag_by_slug.sql", slug)
        .fetch_optional(pool)
        .await
}

pub async fn get_tags_for_post(pool: &PgPool, post_id: Uuid) -> Result<Vec<Tag>, sqlx::Error> {
    sqlx::query_file_as!(Tag, "sql/queries/tags/get_tags_for_post.sql", post_id)
        .fetch_all(pool)
        .await
}

pub async fn get_published_posts_by_tag(
    pool: &PgPool,
    tag_slug: &str,
) -> Result<Vec<Post>, sqlx::Error> {
    sqlx::query_file_as!(
        Post,
        "sql/queries/posts/get_published_posts_by_tag.sql",
        tag_slug
    )
    .fetch_all(pool)
    .await
}
