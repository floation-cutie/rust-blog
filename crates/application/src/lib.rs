use std::{cmp::Reverse, collections::BTreeMap, sync::Arc};

use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;

pub const APP_NAME: &str = "rust-blog";

pub struct BlogStatus {
    pub health: &'static str,
    pub published_posts: usize,
}

pub struct Topic<'a> {
    pub label: &'a str,
    pub count: usize,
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

    /// Count each published post once per tag, most common topics first.
    pub fn topics(&self) -> Vec<Topic<'_>> {
        let mut counts = BTreeMap::<&str, usize>::new();
        for post in self.list_posts() {
            for tag in post.tags() {
                *counts.entry(tag).or_default() += 1;
            }
        }
        let mut topics: Vec<_> =
            counts.into_iter().map(|(label, count)| Topic { label, count }).collect();
        // Stable sorting preserves alphabetical order for ties.
        topics.sort_by_key(|topic| Reverse(topic.count));
        topics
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
        assert!(app.topics().is_empty());
    }

    #[test]
    fn reading_from_a_snapshot() {
        let app = BlogApplication::new(Catalog(vec![rust_blog_testkit::sample_post()]));
        assert_eq!(app.get_post_by_slug("sample").unwrap().title(), "Rust & <HTML>");
        assert!(app.get_post_by_slug("absent").is_none());
        assert_eq!(app.list_posts_by_tag("rust")[0].slug(), app.feed()[0].slug());
        assert!(app.list_posts_by_tag("rus").is_empty());
    }

    #[test]
    fn topic_counts_include_shared_posts_and_break_ties_alphabetically() {
        let newer = Post::new(
            rust_blog_domain::PostMetadata {
                slug: "state".into(),
                title: "Shared state".into(),
                date: "2026-06-12".into(),
                tags: vec!["rust".into(), "axum".into()],
                summary: "Sharing posts in Axum".into(),
            },
            "<p>Shared state</p>".into(),
        )
        .unwrap();
        let app = BlogApplication::new(Catalog(vec![newer, rust_blog_testkit::sample_post()]));
        let counts: Vec<_> =
            app.topics().into_iter().map(|topic| (topic.label, topic.count)).collect();
        assert_eq!(counts, [("rust", 2), ("axum", 1), ("web", 1)]);
        let rust: Vec<_> = app.list_posts_by_tag("rust").into_iter().map(Post::slug).collect();
        assert_eq!(rust, ["state", "sample"]);
    }
}
