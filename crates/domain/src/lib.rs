use serde::{Deserialize, Serialize};
use time::{Date, macros::format_description};

pub const CONTENT_INDEX_FILE: &str = "content.index.bin";

/// The serialized index contains metadata only. A validated slug identifies its HTML fragment.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PostMetadata {
    pub slug: String,
    pub title: String,
    pub date: String,
    pub tags: Vec<String>,
    pub summary: String,
}

fn valid_segment(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

impl PostMetadata {
    pub fn validate(&self) -> Result<Date, &'static str> {
        if !valid_segment(&self.slug) {
            return Err("slug must be lowercase words or numbers separated by hyphens");
        }
        if self.title.trim().is_empty() || self.summary.trim().is_empty() {
            return Err("title and summary are required");
        }
        if self.tags.is_empty()
            || self
                .tags
                .iter()
                .enumerate()
                .any(|(i, tag)| !valid_segment(tag) || self.tags[..i].contains(tag))
        {
            return Err("tags must be unique, nonempty URL slugs");
        }
        let date = Date::parse(&self.date, format_description!("[year]-[month]-[day]"))
            .map_err(|_| "expected a valid YYYY-MM-DD date")?;
        if date.year() < 1900 || self.date.len() != 10 {
            return Err("date must be representable in an RSS feed");
        }
        Ok(date)
    }
}

#[derive(Debug, Clone)]
pub struct Post {
    metadata: PostMetadata,
    date: Date,
    html: String,
}

impl Post {
    pub fn new(metadata: PostMetadata, html: String) -> Result<Self, &'static str> {
        let date = metadata.validate()?;
        if html.trim().is_empty() {
            return Err("empty post body");
        }
        Ok(Self { metadata, date, html })
    }

    pub fn slug(&self) -> &str {
        &self.metadata.slug
    }
    pub fn title(&self) -> &str {
        &self.metadata.title
    }
    pub fn date(&self) -> Date {
        self.date
    }
    pub fn tags(&self) -> &[String] {
        &self.metadata.tags
    }
    pub fn summary(&self) -> &str {
        &self.metadata.summary
    }
    pub fn html(&self) -> &str {
        &self.html
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata() -> PostMetadata {
        PostMetadata {
            slug: "rust-2024".into(),
            title: "Rust".into(),
            date: "2024-02-29".into(),
            tags: vec!["rust".into()],
            summary: "About Rust".into(),
        }
    }

    #[test]
    fn reject_invalid_slug_and_tag_paths() {
        for value in ["", ".", "../foo", "a/b", "a--b", "-rust", "foo-", "A", "a b", "%20"] {
            assert!(PostMetadata { slug: value.into(), ..metadata() }.validate().is_err());
            assert!(PostMetadata { tags: vec![value.into()], ..metadata() }.validate().is_err());
        }
        for tags in [vec![], vec!["rust".into(), "rust".into()]] {
            assert!(PostMetadata { tags, ..metadata() }.validate().is_err());
        }
    }

    #[test]
    fn date_and_body_are_required() {
        assert!(Post::new(metadata(), "<p>Rust</p>".into()).is_ok());
        assert!(Post::new(metadata(), " ".into()).is_err());
        for date in ["2023-02-29", "2024-2-29", "2024-13-01", "2024-12-00", ""] {
            assert!(PostMetadata { date: date.into(), ..metadata() }.validate().is_err());
        }
    }
}
