#[must_use]
pub fn startup_message() -> String {
    format!(
        "{} server bootstrap ready: {}",
        rust_blog_web_api::service_name(),
        rust_blog_web_api::healthz()
    )
}

#[cfg(test)]
mod tests {
    use super::startup_message;

    #[test]
    fn startup_message_mentions_health_status() {
        assert!(startup_message().contains("ok"));
    }
}
