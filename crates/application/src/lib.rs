use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;

pub const APP_NAME: &str = "rust-blog";

#[derive(Debug, Clone)]
pub struct BlogApplication<R> {
    posts: R,
}

impl<R> BlogApplication<R> {
    #[must_use]
    pub fn new(posts: R) -> Self {
        Self { posts }
    }
}

impl<R: PostRepository> BlogApplication<R> {
    #[must_use]
    pub fn list_posts(&self) -> Vec<Post> {
        self.posts.list_posts()
    }
}

#[cfg(test)]
mod tests {
    use rust_blog_domain::Post;
    use rust_blog_ports::PostRepository;

    use super::{APP_NAME, BlogApplication};

    struct StubRepository;

    impl PostRepository for StubRepository {
        fn list_posts(&self) -> Vec<Post> {
            vec![Post::new("stage-0", "Stage 0")]
        }
    }

    #[test]
    fn app_lists_posts_through_port() {
        let app = BlogApplication::new(StubRepository);

        assert_eq!(app.list_posts()[0].title(), "Stage 0");
        assert_eq!(APP_NAME, "rust-blog");
    }
}
