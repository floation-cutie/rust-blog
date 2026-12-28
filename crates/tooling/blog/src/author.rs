use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt, path::Path, process::Command};

use anyhow::{Result, ensure};

use super::private_file;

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, os::unix::fs::PermissionsExt};

    #[test]
    fn exclusive_private_creation() -> Result<()> {
        let path = env::temp_dir().join(super::super::token()?);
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
