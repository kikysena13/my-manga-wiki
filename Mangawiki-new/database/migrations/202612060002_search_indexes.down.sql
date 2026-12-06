ALTER TABLE articles
    DROP INDEX idx_articles_slug_published,
    DROP INDEX idx_articles_updated;

ALTER TABLE categories DROP INDEX idx_categories_name;
ALTER TABLE tags DROP INDEX idx_tags_name;
