//! The packer and the server consume the same validated, in-memory catalog.

mod stage;
mod verify;

use std::{
    collections::BTreeSet,
    ffi::{OsStr, OsString},
    fs,
    io::Write,
    path::Path,
};

use anyhow::{Context, Result, anyhow, ensure};
use rust_blog_domain::{CONTENT_INDEX_FILE, Post, PostMetadata};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const FORMAT_VERSION: u32 = 1;
const MANIFEST: &str = "manifest.json";
const MAX_INDEX: usize = 16 * 1024 * 1024;
const MAX_MANIFEST: usize = 1024 * 1024;
pub const MAX_ARCHIVE: u64 = 128 * 1024 * 1024;

fn is_hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

struct Payload {
    index: Vec<u8>,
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
        Ok(Self { index, posts })
    }

    fn from_checked_dir(dir: &Path, mut names: BTreeSet<OsString>) -> Result<Self> {
        // Count alone misses case-only substitutions on case-insensitive hosts.
        let payload = Self::read(|name| {
            ensure!(names.remove(OsStr::new(name)), "missing {name}");
            Ok(fs::read(dir.join(name))?)
        })?;
        ensure!(names.is_empty(), "unexpected content files");
        Ok(payload)
    }

    fn files(&self) -> impl Iterator<Item = (String, &[u8])> {
        std::iter::once((CONTENT_INDEX_FILE.to_owned(), self.index.as_slice()))
            .chain(self.posts.iter().map(|p| (format!("{}.html", p.slug()), p.html().as_bytes())))
    }
}

/// Fixed catalogs include Bazel runfiles, which may be symlinks.
pub fn load_posts(dir: &Path) -> Result<Vec<Post>> {
    let payload = Payload::read(|name| {
        let path = dir.join(name);
        fs::read(&path).with_context(|| format!("cannot load {}", path.display()))
    })?;
    Ok(payload.posts)
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format_version: u32,
    source_commit: String,
    files: Vec<FileRecord>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct FileRecord {
    path: String,
    size: usize,
    sha256: String,
}

/// Hash and ship exactly the bytes that were validated, even if the input changes later.
pub struct Bundle {
    manifest: Vec<u8>,
    payload: Payload,
}

impl Bundle {
    fn new(payload: Payload, commit: &str) -> Result<Self> {
        ensure!(is_hex(commit, 40), "expected the full lowercase Git commit");
        let files = payload
            .files()
            .map(|(path, data)| FileRecord {
                path,
                size: data.len(),
                sha256: format!("{:x}", Sha256::digest(data)),
            })
            .collect();
        let manifest = serde_json::to_vec(&Manifest {
            format_version: FORMAT_VERSION,
            source_commit: commit.to_owned(),
            files,
        })?;
        ensure!(manifest.len() <= MAX_MANIFEST, "oversized manifest");
        Ok(Self { manifest, payload })
    }

    pub fn pack(dir: &Path, commit: &str) -> Result<Self> {
        let payload = Payload::from_checked_dir(dir, check_directory(dir)?)?;
        Self::new(payload, commit)
    }

    fn files(&self) -> impl Iterator<Item = (String, &[u8])> {
        std::iter::once((MANIFEST.to_owned(), self.manifest.as_slice())).chain(self.payload.files())
    }

    /// Fixed headers and index order make the release ID independent of machine and mtime.
    pub fn write(&self, output: impl Write) -> Result<()> {
        let mut archive = tar::Builder::new(output);
        for (path, data) in self.files() {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            archive.append_data(&mut header, path, data)?;
        }
        archive.finish()?;
        Ok(())
    }

    pub fn digest(&self) -> Result<String> {
        let mut hash = Sha256::new();
        self.write(&mut hash)?;
        Ok(format!("{:x}", hash.finalize()))
    }
}

fn check_directory(dir: &Path) -> Result<BTreeSet<OsString>> {
    ensure!(dir.symlink_metadata()?.is_dir(), "expected a regular directory");
    let mut remaining = MAX_ARCHIVE;
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let meta = entry.metadata()?;
        ensure!(meta.is_file(), "expected regular content files");
        #[cfg(unix)]
        ensure!(std::os::unix::fs::MetadataExt::nlink(&meta) == 1, "unexpected hard link");
        if name == CONTENT_INDEX_FILE {
            ensure!(meta.len() <= MAX_INDEX as u64, "oversized index");
        } else if name == MANIFEST {
            ensure!(meta.len() <= MAX_MANIFEST as u64, "oversized manifest");
        }
        // Account for at least one tar header even for empty files.
        remaining = remaining
            .checked_sub(512)
            .and_then(|n| n.checked_sub(meta.len()))
            .context("oversized content")?;
        names.insert(name);
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn encoded(slugs: &[&str]) -> Vec<u8> {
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

    #[test]
    fn reproducible_archive_contains_only_indexed_files() -> Result<()> {
        let payload = Payload::read(|name| match name {
            CONTENT_INDEX_FILE => Ok(encoded(&["rust"])),
            "rust.html" => Ok(b"<p>rust</p>".to_vec()),
            _ => unreachable!(),
        })?;
        let bundle = Bundle::new(payload, &"a".repeat(40))?;
        let manifest: Manifest = serde_json::from_slice(&bundle.manifest)?;
        assert_eq!(manifest.format_version, 1);
        assert_eq!(manifest.source_commit, "a".repeat(40));
        assert_eq!(manifest.files.len(), 2);
        assert_eq!(manifest.files[1].path, "rust.html");
        assert_eq!(manifest.files[1].size, 11);
        assert_eq!(manifest.files[1].sha256, format!("{:x}", Sha256::digest(b"<p>rust</p>")));
        let mut bytes = vec![];
        bundle.write(&mut bytes)?;
        assert_eq!(bundle.digest()?, format!("{:x}", Sha256::digest(&bytes)));
        let mut tar = tar::Archive::new(bytes.as_slice());
        let names = tar
            .entries()?
            .map(|entry| entry.unwrap().path().unwrap().into_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [Path::new(MANIFEST), Path::new(CONTENT_INDEX_FILE), Path::new("rust.html")]
        );
        Ok(())
    }
}
