//! The packer and the server consume the same validated, in-memory catalog.

use std::{collections::BTreeSet, fs, path::Path};

use anyhow::{Context, Result, anyhow, ensure};
use rust_blog_domain::{CONTENT_INDEX_FILE, Post, PostMetadata};

const MAX_INDEX: usize = 16 * 1024 * 1024;

struct Payload {
    posts: Vec<Post>,
}

impl Payload {
    // Names come only from the validated index, never from an archive path.
    fn read(mut read: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Self> {
        let index = read(CONTENT_INDEX_FILE)?;
        ensure!(index.len() <= MAX_INDEX, "oversized content index");
        let (entries, used): (Vec<PostMetadata>, _) = bincode_next::serde::decode_from_slice(
            &index,
            bincode_next::config::standard().with_limit::<MAX_INDEX>(),
        )?;
        ensure!(used == index.len(), "trailing data in content index");
        let mut posts = Vec::with_capacity(entries.len());
        let mut slugs = BTreeSet::new();
        for meta in entries {
            meta.validate().map_err(|e| anyhow!(e))?;
            ensure!(slugs.insert(meta.slug.clone()), "duplicate slug {}", meta.slug);
            let html = String::from_utf8(read(&format!("{}.html", meta.slug))?)?;
            posts.push(Post::new(meta, html).map_err(|e| anyhow!(e))?);
        }
        ensure!(
            posts.windows(2).all(|p| p[0].date() > p[1].date()
                || (p[0].date() == p[1].date() && p[0].slug() < p[1].slug())),
            "posts must be sorted by descending date then slug"
        );
        Ok(Self { posts })
    }

    fn from_dir(dir: &Path) -> Result<Self> {
        Self::read(|name| {
            let path = dir.join(name);
            fs::read(&path).with_context(|| format!("cannot load {}", path.display()))
        })
    }
}

/// Fixed catalogs include Bazel runfiles, which may be symlinks.
pub fn load_posts(dir: &Path) -> Result<Vec<Post>> {
    Ok(Payload::from_dir(dir)?.posts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(slugs: &[&str]) -> Vec<u8> {
        let entries: Vec<_> = slugs
            .iter()
            .map(|slug| PostMetadata {
                slug: (*slug).into(),
                title: "Rust".into(),
                date: "2026-04-01".into(),
                tags: vec!["rust".into()],
                summary: "Rust post".into(),
            })
            .collect();
        bincode_next::serde::encode_to_vec(entries, bincode_next::config::standard()).unwrap()
    }

    #[test]
    fn accept_a_valid_index_and_reject_duplicates_or_reversed_ties() -> Result<()> {
        let read = |slugs: &[&str]| {
            Payload::read(|name| match name {
                CONTENT_INDEX_FILE => Ok(encoded(slugs)),
                _ => Ok(name.as_bytes().to_vec()),
            })
        };
        assert_eq!(read(&["a", "b"])?.posts[0].html(), "a.html");
        assert!(read(&["b", "a"]).is_err());
        assert!(read(&["a", "a"]).is_err());
        Ok(())
    }

    #[test]
    fn validate_before_reading_fragments() {
        for index in [encoded(&["../bad"]), vec![1, 2, 3]] {
            assert!(
                Payload::read(|name| {
                    assert_eq!(name, CONTENT_INDEX_FILE);
                    Ok(index.clone())
                })
                .is_err()
            );
        }
        assert!(
            Payload::read(|name| {
                ensure!(name == CONTENT_INDEX_FILE, "missing");
                Ok(encoded(&["missing"]))
            })
            .is_err()
        );
    }
}
