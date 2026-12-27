use std::{collections::BTreeMap, sync::Arc};

use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;

pub const APP_NAME: &str = "rust-blog";

pub struct BlogStatus {
    pub health: &'static str,
    pub published_posts: usize,
}

#[derive(Clone)]
pub struct BlogApplication {
    posts: Arc<dyn PostRepository>,
}

impl BlogApplication {
    pub fn new(posts: impl PostRepository + 'static) -> Self {
        Self { posts: Arc::new(posts) }
    }

    pub fn list_posts(&self) -> &[Post] {
        self.posts.list_posts()
    }

    // A malformed snapshot prevents startup. An empty published catalog is healthy.
    pub fn status(&self) -> BlogStatus {
        BlogStatus { health: "ok", published_posts: self.list_posts().len() }
    }

    pub fn get_post_by_slug(&self, slug: &str) -> Option<&Post> {
        self.posts.get_post_by_slug(slug)
    }

    pub fn list_posts_by_tag(&self, tag: &str) -> Vec<&Post> {
        self.posts.list_posts_by_tag(tag)
    }

    pub fn tags(&self) -> BTreeMap<&str, usize> {
        let mut tags = BTreeMap::new();
        for tag in self.list_posts().iter().flat_map(Post::tags) {
            *tags.entry(tag.as_str()).or_default() += 1;
        }
        tags
    }

    pub fn feed(&self) -> &[Post] {
        let posts = self.list_posts();
        &posts[..posts.len().min(20)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Catalog(Vec<Post>);
    impl PostRepository for Catalog {
        fn list_posts(&self) -> &[Post] {
            &self.0
        }
    }

    #[test]
    fn an_empty_catalog_is_healthy() {
        let app = BlogApplication::new(Catalog(vec![]));
        assert_eq!(app.status().health, "ok");
        assert_eq!(app.status().published_posts, 0);
        assert!(app.feed().is_empty());
    }

    #[test]
    fn reading_from_a_snapshot() {
        let app = BlogApplication::new(Catalog(vec![rust_blog_testkit::sample_post()]));
        assert_eq!(app.get_post_by_slug("sample").unwrap().title(), "Rust & <HTML>");
        assert!(app.get_post_by_slug("absent").is_none());
        assert_eq!(app.tags()["rust"], 1);
        assert_eq!(app.list_posts_by_tag("rust")[0].slug(), app.feed()[0].slug());
        assert!(app.list_posts_by_tag("rus").is_empty());
    }
}
