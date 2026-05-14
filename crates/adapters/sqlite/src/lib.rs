use rust_blog_domain::Post;
use rust_blog_ports::PostRepository;

#[derive(Debug, Default, Clone, Copy)]
pub struct SqlitePostRepository;

impl PostRepository for SqlitePostRepository {
    fn list_posts(&self) -> Vec<Post> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use rust_blog_ports::PostRepository;

    use super::SqlitePostRepository;

    #[test]
    fn sqlite_adapter_starts_empty() {
        assert!(SqlitePostRepository.list_posts().is_empty());
    }
}
