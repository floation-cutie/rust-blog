use std::{env, fs, fs::File, path::Path};

use anyhow::{Result, bail, ensure};
use rust_blog_content_bundle::{Bundle, MAX_ARCHIVE};

fn pack(dir: &Path, commit: &str, archive: &Path) -> Result<()> {
    let bundle = Bundle::pack(dir, commit)?;
    let mut out = File::create_new(archive)?;
    let mut write = || -> Result<()> {
        bundle.write(&mut out)?;
        ensure!(out.metadata()?.len() <= MAX_ARCHIVE, "oversized archive");
        Ok(())
    };
    if let Err(error) = write() {
        let _ = fs::remove_file(archive);
        return Err(error);
    }
    println!("{}", bundle.digest()?);
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [cmd, dir, commit, archive] if cmd == "pack" => {
            pack(Path::new(dir), commit, Path::new(archive))?;
        }
        [cmd, archive, digest, commit] if cmd == "verify" => {
            Bundle::verify(File::open(archive)?, digest, commit)?;
        }
        [cmd, archive, digest, commit, root] if cmd == "stage" => {
            let dir = Bundle::stage(File::open(archive)?, digest, commit, Path::new(root))?;
            println!("{}", dir.display());
        }
        [cmd, dir, digest] if cmd == "inspect" => {
            let posts = Bundle::load_release(Path::new(dir), digest)?;
            let catalog: Vec<_> =
                posts.iter().map(|post| (post.slug(), post.title(), post.tags())).collect();
            serde_json::to_writer(std::io::stdout().lock(), &catalog)?;
        }
        _ => bail!(
            "usage: pack COMPILED_DIR COMMIT NEW_ARCHIVE | verify ARCHIVE SHA256 COMMIT | \
             stage ARCHIVE SHA256 COMMIT ROOT | inspect RELEASE_DIR SHA256"
        ),
    }
    Ok(())
}
