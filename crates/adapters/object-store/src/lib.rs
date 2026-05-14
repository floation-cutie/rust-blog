pub const ADAPTER_NAME: &str = "object-store";

#[must_use]
pub fn adapter_name() -> &'static str {
    ADAPTER_NAME
}

#[cfg(test)]
mod tests {
    use super::adapter_name;

    #[test]
    fn exposes_adapter_name() {
        assert_eq!(adapter_name(), "object-store");
    }
}
