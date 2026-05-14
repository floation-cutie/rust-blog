pub const TOOL_NAME: &str = "blog";

#[must_use]
pub fn tool_name() -> &'static str {
    TOOL_NAME
}

#[cfg(test)]
mod tests {
    use super::tool_name;

    #[test]
    fn exposes_tool_name() {
        assert_eq!(tool_name(), "blog");
    }
}
