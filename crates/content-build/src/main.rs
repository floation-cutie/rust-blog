use std::{env, path::PathBuf};

use anyhow::{Context, Result};

fn main() -> Result<()> {
    let mut paths = env::args_os().skip(1).map(PathBuf::from);
    let output = paths.next().context("usage: content-build OUTPUT_DIR [POST.md ...]")?;
    rust_blog_content_build::build(&output, paths.collect())
}
