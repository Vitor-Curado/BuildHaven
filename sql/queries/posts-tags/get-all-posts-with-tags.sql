SELECT
    p.id,
    p.title,
    p.meta_description,
    p.slug,
    p.content,
    p.status,
    p.views,
    p.published_at,
    p.created_at,
    p.updated_at,

    t.id AS tag_id,
    t.name AS tag_name,
    t.slug AS tag_slug,
    t.created_at AS tag_created_at,
    t.colour AS tag_colour,
    t.published AS tag_published

FROM posts p
LEFT JOIN posts_tags pt
    ON p.id = pt.post_id
LEFT JOIN tags t
    ON pt.tag_id = t.id

ORDER BY p.created_at DESC, p.id, t.name;
