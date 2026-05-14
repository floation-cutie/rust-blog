use rust_blog_domain::Post;

#[must_use]
pub fn sample_post() -> Post {
    Post::new("sample", "Sample Post")
}

#[cfg(test)]
mod tests {
    use super::sample_post;

    #[test]
    fn sample_post_has_stable_slug() {
        assert_eq!(sample_post().slug(), "sample");
    }
}
