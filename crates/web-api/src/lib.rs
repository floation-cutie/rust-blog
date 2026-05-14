use rust_blog_application::APP_NAME;

pub const HEALTH_PATH: &str = "/healthz";

#[must_use]
pub fn healthz() -> &'static str {
    "ok"
}

#[must_use]
pub fn service_name() -> &'static str {
    APP_NAME
}

#[cfg(test)]
mod tests {
    use super::{HEALTH_PATH, healthz, service_name};

    #[test]
    fn health_endpoint_contract_is_stable() {
        assert_eq!(HEALTH_PATH, "/healthz");
        assert_eq!(healthz(), "ok");
        assert_eq!(service_name(), "rust-blog");
    }
}
