UPDATE posts
SET
    title = $2,
    meta_description = $3,
    content = $4,
    slug = $5,
    updated_at = NOW()
WHERE id = $1;
