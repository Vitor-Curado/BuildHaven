INSERT INTO posts (id, title, meta_description, slug, content)
    VALUES ($1, $2, $3, $4, $5)
    RETURNING 
        id, 
        title, 
        meta_description,
        slug,
        content,
        status,
        views,
        published_at, 
        created_at, 
        updated_at;