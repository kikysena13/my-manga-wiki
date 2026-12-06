ALTER TABLE articles
    ADD INDEX idx_articles_slug_published (slug, is_published),
    ADD INDEX idx_articles_updated (updated_at);

ALTER TABLE categories ADD INDEX idx_categories_name (name);
ALTER TABLE tags ADD INDEX idx_tags_name (name);
