use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    process::Command,
};

use anyhow::{Result, ensure};

use super::{catalog, private_file, sources, token};

const TITLE: &str = "Untitled draft";
const SUMMARY: &str = "Write a summary before publishing.";
const BODY: &str = "Write your post here.";

fn today() -> Result<String> {
    let output = Command::new("date").arg("+%Y-%m-%d").output()?;
    ensure!(output.status.success(), "could not get local date");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn write_new(path: &Path, text: &str) -> Result<()> {
    let mut file = OpenOptions::new().create_new(true).write(true).mode(0o600).open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

pub fn new(slug: &str) -> Result<()> {
    let file = private_file(slug, true)?;
    let text = format!(
        "---\ntitle: \"{TITLE}\"\nslug: {slug}\ndate: {}\ntags: [rust]\nsummary: \"{SUMMARY}\"\n---\n\n{BODY}\n",
        today()?
    );
    write_new(&file, &text)?;
    println!("Created {}\nPreview with make preview SLUG={slug}", file.display());
    Ok(())
}

fn dated(text: &str, date: &str) -> Result<String> {
    ensure!(
        ![TITLE, SUMMARY, BODY].iter().any(|s| text.contains(s)),
        "replace the title, summary and body placeholders first"
    );
    let mut lines = text.split_inclusive('\n');
    ensure!(lines.next().is_some_and(|line| line.trim_end() == "---"), "missing YAML header");
    let mut output = String::from("---\n");
    let mut found = false;
    for line in lines.by_ref() {
        if line.trim_end() == "---" {
            ensure!(found, "expected a top-level date field");
            output.push_str(line);
            output.extend(lines);
            return Ok(output);
        }
        if line.starts_with("date:") {
            ensure!(!found, "duplicate date");
            found = true;
            output.push_str(&format!("date: {date}\n"));
        } else {
            output.push_str(line);
        }
    }
    anyhow::bail!("unterminated YAML header")
}

fn promote(draft: &Path, posts: &Path, slug: &str, date: &str) -> Result<()> {
    ensure!(draft.symlink_metadata()?.is_file(), "expected a regular draft");
    ensure!(posts.symlink_metadata()?.is_dir(), "expected a regular posts directory");
    let text = dated(&fs::read_to_string(draft)?, date)?;
    // Validate the exact bytes being promoted. A concurrent editor save must
    // never change the candidate or the finished post. Keep it outside Git
    // until a no-clobber link makes the complete file visible in one step.
    let candidate = draft.with_file_name(format!(".publish-{}", token()?));
    write_new(&candidate, &text)?;
    let result = (|| -> Result<()> {
        let post = catalog(vec![candidate.clone()])?;
        ensure!(post.0[0].slug() == slug, "slug and filename must match");
        let published = catalog(sources(posts)?)?;
        ensure!(!published.0.iter().any(|p| p.slug() == slug), "slug already published");
        fs::hard_link(&candidate, posts.join(format!("{slug}.md")))?;
        Ok(())
    })();
    fs::remove_file(candidate)?;
    result
}

pub fn publish(slug: &str) -> Result<()> {
    let draft = private_file(slug, false)?;
    promote(&draft, Path::new(super::POSTS), slug, &today()?)?;
    println!(
        "Prepared content/posts/{slug}.md for review. The original is still private. Nothing was staged or pushed."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, os::unix::fs::PermissionsExt};

    #[test]
    fn publication_uses_a_validated_independent_copy() -> Result<()> {
        let root = env::temp_dir().join(token()?);
        let posts = root.join("posts");
        fs::create_dir_all(&posts)?;
        let draft = root.join("example.md");
        let post = posts.join("example.md");
        let publish = || promote(&draft, &posts, "example", "2026-06-01");
        let source = "---\nslug: example\ntitle: Test\ndate: 2025-01-01\ntags: [rust]\nsummary: A note\n---\ndate: keep this line\n";
        for bad in [
            source.replace("Test", TITLE),
            source.replace("example", "other"),
            source.replace("[rust]", "[]"),
            "unfinished".into(),
        ] {
            fs::write(&draft, bad)?;
            assert!(publish().is_err());
            assert!(!post.exists());
        }
        fs::write(&draft, source)?;
        fs::write(&post, source.replace("example", "existing"))?;
        assert!(publish().is_err());
        assert_eq!(fs::read_to_string(&post)?, source.replace("example", "existing"));
        fs::remove_file(&post)?;
        publish()?;
        assert_eq!(fs::read_to_string(&draft)?, source);
        fs::write(&draft, "private revision")?;
        assert_eq!(fs::read_to_string(&post)?, source.replace("2025-01-01", "2026-06-01"));
        fs::rename(&post, posts.join("alternate.md"))?;
        fs::write(&draft, source)?;
        assert!(publish().is_err());
        assert!(!post.exists());
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn exclusive_private_creation() -> Result<()> {
        let path = env::temp_dir().join(token()?);
        write_new(&path, "Original")?;
        assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o077, 0);
        assert!(write_new(&path, "Replacement").is_err());
        assert_eq!(fs::read_to_string(&path)?, "Original");
        fs::remove_file(path)?;
        for invalid in ["", "..", "../escape", "x/y", "-bad", "two--words", "x.md"] {
            assert!(private_file(invalid, false).is_err());
        }
        Ok(())
    }
}
