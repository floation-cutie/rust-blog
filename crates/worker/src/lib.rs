#[must_use]
pub fn worker_name() -> &'static str {
    rust_blog_application::APP_NAME
}

#[cfg(test)]
mod tests {
    use super::worker_name;

    #[test]
    fn worker_uses_application_name() {
        assert_eq!(worker_name(), "rust-blog");
    }
}
