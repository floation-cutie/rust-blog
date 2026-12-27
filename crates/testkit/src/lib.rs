use rust_blog_domain::{Post, PostMetadata};

pub fn sample_post() -> Post {
    Post::new(
        PostMetadata {
            slug: "sample".into(),
            title: "Rust & <HTML>".into(),
            date: "2026-05-10".into(),
            tags: vec!["rust".into(), "web".into()],
            summary: "A < B & C".into(),
        },
        "<p>Sample post</p>".into(),
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixture_preserves_raw_metadata_and_rendered_body() {
        let post = super::sample_post();
        assert_eq!(post.slug(), "sample");
        assert!(post.title().contains('<'));
        assert!(post.html().starts_with("<p>"));
    }
}
