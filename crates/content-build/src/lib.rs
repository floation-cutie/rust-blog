pub const CONTENT_INDEX_FILE: &str = "content.index.bin";

#[must_use]
pub fn output_index_file() -> &'static str {
    CONTENT_INDEX_FILE
}

#[cfg(test)]
mod tests {
    use super::output_index_file;

    #[test]
    fn output_file_contract_is_stable() {
        assert_eq!(output_index_file(), "content.index.bin");
    }
}
