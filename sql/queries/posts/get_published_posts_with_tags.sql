
SELECT
    -- Post fields
    p.id,
    p.title,
    p.seo_title,
    p.meta_description,
    p.slug,
    p.content,
    p.status,
    p.views,
    p.published_at,
    p.created_at,
    p.updated_at,
    -- Tag fields (nullable because of LEFT JOIN)
    t.id AS "tag_id?",
    t.name AS "tag_name?",
    t.slug AS "tag_slug?",
    t.created_at AS "tag_created_at?",
    t.colour AS "tag_colour?",
    t.published AS "tag_published?"
FROM posts AS p
LEFT JOIN posts_tags AS pt ON pt.post_id = p.id
LEFT JOIN tags AS t ON t.id = pt.tag_id
WHERE p.status = $1
ORDER BY
    p.published_at DESC NULLS LAST,
    p.created_at DESC,
    t.name ASC;
