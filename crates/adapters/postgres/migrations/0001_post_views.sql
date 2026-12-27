CREATE TABLE post_views (
    slug TEXT PRIMARY KEY,
    views BIGINT NOT NULL CHECK (views > 0)
);
