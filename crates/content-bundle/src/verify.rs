use std::io::{self, Read, Seek};

use super::*;

impl Bundle {
    /// Verify the trusted archive ID before parsing any member. No archive
    /// paths are extracted. Only names derived from validated slugs can pass.
    pub fn verify(mut input: impl Read + Seek, digest: &str, commit: &str) -> Result<Self> {
        ensure!(is_hex(digest, 64), "expected a lowercase SHA-256");
        let mut hash = Sha256::new();
        input.rewind()?;
        let size = io::copy(&mut input.by_ref().take(MAX_ARCHIVE + 1), &mut hash)?;
        ensure!(size <= MAX_ARCHIVE, "oversized archive");
        ensure!(format!("{:x}", hash.finalize()) == digest, "archive digest mismatch");

        input.rewind()?;
        let mut archive = tar::Archive::new(input.take(size));
        let mut entries = archive.entries()?;
        let mut remaining = size;
        let mut next = |name: &str| -> Result<Vec<u8>> {
            let mut entry = entries.next().with_context(|| format!("missing {name}"))??;
            ensure!(
                entry.header().entry_type() == tar::EntryType::Regular
                    && entry.path_bytes().as_ref() == name.as_bytes(),
                "expected regular file {name}"
            );
            let len = entry.size();
            remaining = remaining.checked_sub(len).context("oversized entry")?;
            match name {
                MANIFEST => ensure!(len <= MAX_MANIFEST as u64, "oversized manifest"),
                CONTENT_INDEX_FILE => ensure!(len <= MAX_INDEX as u64, "oversized index"),
                _ => {}
            }
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            ensure!(bytes.len() as u64 == len, "truncated {name}");
            Ok(bytes)
        };
        let manifest = next(MANIFEST)?;
        let payload = Payload::read(next)?;
        ensure!(entries.next().is_none(), "unexpected archive member");
        Self::checked(payload, &manifest, digest, Some(commit))
    }

    /// Verify the exact bytes that the worker will publish, even after a restart.
    pub fn load_release(dir: &Path, digest: &str) -> Result<Vec<Post>> {
        let count = check_directory(dir)?;
        let path = dir.join(MANIFEST);
        ensure!(path.metadata()?.len() <= MAX_MANIFEST as u64, "oversized manifest");
        let manifest = fs::read(path)?;
        let payload = Payload::from_dir(dir)?;
        ensure!(count == 2 + payload.posts.len(), "unexpected files in release");
        Ok(Self::checked(payload, &manifest, digest, None)?.payload.posts)
    }

    fn checked(payload: Payload, bytes: &[u8], digest: &str, commit: Option<&str>) -> Result<Self> {
        let manifest: Manifest = serde_json::from_slice(bytes)?;
        ensure!(manifest.format_version == FORMAT_VERSION, "unsupported content format");
        if let Some(expected) = commit {
            ensure!(expected == manifest.source_commit, "source commit mismatch");
        }
        // Canonical bytes bind every path, size and checksum. Re-encoding the
        // tar also rejects hidden metadata, trailing bytes and incomplete padding.
        let bundle = Self::new(payload, &manifest.source_commit)?;
        ensure!(bundle.manifest == bytes, "manifest does not match the catalog");
        ensure!(bundle.digest()? == digest, "release digest mismatch");
        Ok(bundle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::encoded;
    use std::io::Cursor;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn sample() -> Result<Bundle> {
        Bundle::new(
            Payload::read(|path| match path {
                CONTENT_INDEX_FILE => Ok(encoded(&["sample"])),
                _ => Ok(b"first".to_vec()),
            })?,
            COMMIT,
        )
    }

    fn archive(bundle: &Bundle) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        bundle.write(&mut bytes)?;
        Ok(bytes)
    }

    #[test]
    fn require_both_trusted_inputs_and_canonical_tar() -> Result<()> {
        let bundle = sample()?;
        let mut bytes = archive(&bundle)?;
        let digest = bundle.digest()?;
        let read = Bundle::verify(Cursor::new(&bytes), &digest, COMMIT)?;
        assert_eq!(read.payload.posts[0].html(), "first");
        assert!(Bundle::verify(Cursor::new(&bytes), &digest, &"a".repeat(40)).is_err());
        assert!(Bundle::verify(Cursor::new(&bytes), &"b".repeat(64), COMMIT).is_err());
        bytes.pop();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        assert!(Bundle::verify(Cursor::new(&bytes), &hash, COMMIT).is_err());
        Ok(())
    }

    #[test]
    fn even_a_matching_outer_digest_cannot_hide_wrong_metadata() -> Result<()> {
        let mut bundle = sample()?;
        let original = bundle.manifest.clone();
        for field in ["version", "path", "size", "sha256", "duplicate"] {
            let mut changed: Manifest = serde_json::from_slice(&original)?;
            match field {
                "version" => changed.format_version += 1,
                "path" => changed.files[0].path = "../index".into(),
                "size" => changed.files[1].size += 1,
                "sha256" => changed.files[1].sha256 = "0".repeat(64),
                "duplicate" => changed.files[1].path = CONTENT_INDEX_FILE.to_owned(),
                _ => unreachable!(),
            }
            bundle.manifest = serde_json::to_vec(&changed)?;
            assert!(
                Bundle::verify(Cursor::new(archive(&bundle)?), &bundle.digest()?, COMMIT).is_err(),
                "{field}"
            );
        }
        Ok(())
    }

    #[test]
    fn reject_missing_extra_and_linked_members_before_staging() -> Result<()> {
        use tar::EntryType;
        for invalid in
            [None, Some(EntryType::Link), Some(EntryType::Symlink), Some(EntryType::Regular)]
        {
            let mut tar = tar::Builder::new(Vec::new());
            for (name, bytes) in sample()?.files() {
                if name.ends_with(".html") && invalid.is_none() {
                    continue;
                }
                let mut header = tar::Header::new_gnu();
                header.set_mode(0o644);
                header.set_size(bytes.len() as u64);
                if name.ends_with(".html") {
                    header.set_entry_type(invalid.unwrap());
                }
                tar.append_data(&mut header, name, bytes)?;
            }
            if invalid == Some(EntryType::Regular) {
                let mut header = tar::Header::new_gnu();
                header.set_size(0);
                tar.append_data(&mut header, "extra.html", io::empty())?;
            }
            let bytes = tar.into_inner()?;
            let hash = format!("{:x}", Sha256::digest(&bytes));
            assert!(Bundle::verify(Cursor::new(bytes), &hash, COMMIT).is_err());
        }
        Ok(())
    }
}
