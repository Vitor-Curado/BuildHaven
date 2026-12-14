SELECT
    pt.post_id,
    t.id,
    t.name,
    t.slug,
    t.published, 
    t.created_at,
    t.colour
FROM posts_tags AS pt
INNER JOIN tags AS t ON t.id = pt.tag_id
WHERE pt.post_id = ANY($1)
ORDER BY pt.post_id, t.name ASC;