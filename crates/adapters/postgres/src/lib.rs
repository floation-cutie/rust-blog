use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;

#[derive(Debug, Default, Clone, Copy)]
pub struct PostgresPostRepository;

impl PostRepository for PostgresPostRepository {
    fn list_posts(&self) -> Vec<Post> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use rust_blog_ports::PostRepository;

    use super::PostgresPostRepository;

    #[test]
    fn postgres_adapter_starts_empty() {
        assert!(PostgresPostRepository.list_posts().is_empty());
    }
}
