pub const DEFAULT_SMOKE_SECONDS: u64 = 30;

#[must_use]
pub fn default_smoke_seconds() -> u64 {
    DEFAULT_SMOKE_SECONDS
}

#[cfg(test)]
mod tests {
    use super::default_smoke_seconds;

    #[test]
    fn smoke_duration_matches_stage_1a_plan() {
        assert_eq!(default_smoke_seconds(), 30);
    }
}
