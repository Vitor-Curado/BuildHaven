SELECT id, name, slug, published, created_at, colour
FROM tags
WHERE slug = $1;