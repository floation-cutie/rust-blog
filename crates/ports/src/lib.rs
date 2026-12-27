use rust_blog_domain::Post;

/// The catalog is an immutable snapshot in reverse publication order.
pub trait PostRepository: Send + Sync {
    fn list_posts(&self) -> &[Post];

    fn get_post_by_slug(&self, slug: &str) -> Option<&Post> {
        self.list_posts().iter().find(|post| post.slug() == slug)
    }

    fn list_posts_by_tag(&self, tag: &str) -> Vec<&Post> {
        self.list_posts().iter().filter(|post| post.tags().iter().any(|t| t == tag)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Empty;

    impl PostRepository for Empty {
        fn list_posts(&self) -> &[Post] {
            &[]
        }
    }

    #[test]
    fn empty_catalog_has_no_detail_or_tag_matches() {
        assert!(Empty.get_post_by_slug("first").is_none());
        assert!(Empty.list_posts_by_tag("rust").is_empty());
    }
}
