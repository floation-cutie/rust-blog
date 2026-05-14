#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    slug: String,
    title: String,
}

impl Post {
    #[must_use]
    pub fn new(slug: impl Into<String>, title: impl Into<String>) -> Self {
        Self { slug: slug.into(), title: title.into() }
    }

    #[must_use]
    pub fn slug(&self) -> &str {
        &self.slug
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }
}

#[cfg(test)]
mod tests {
    use super::Post;

    #[test]
    fn post_exposes_slug_and_title() {
        let post = Post::new("hello-rust", "Hello Rust");

        assert_eq!(post.slug(), "hello-rust");
        assert_eq!(post.title(), "Hello Rust");
    }
}
