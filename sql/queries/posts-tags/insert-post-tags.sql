INSERT INTO posts_tags (post_id, tag_id)
SELECT
    $1,
    selected.tag_id
FROM (
    SELECT DISTINCT unnest($2::uuid[]) AS tag_id
) AS selected
ON CONFLICT (post_id, tag_id) DO NOTHING;
