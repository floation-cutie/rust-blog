use rust_blog_domain::Post;

pub trait PostRepository {
    fn list_posts(&self) -> Vec<Post>;
}

#[cfg(test)]
mod tests {
    use rust_blog_domain::Post;

    use super::PostRepository;

    struct StubRepository;

    impl PostRepository for StubRepository {
        fn list_posts(&self) -> Vec<Post> {
            vec![Post::new("first", "First")]
        }
    }

    #[test]
    fn repository_trait_exposes_posts() {
        let posts = StubRepository.list_posts();

        assert_eq!(posts[0].slug(), "first");
    }
}
