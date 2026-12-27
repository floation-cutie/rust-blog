use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use comrak::{
    Options, markdown_to_html_with_plugins, options::Plugins, plugins::syntect::SyntectAdapter,
};
use gray_matter::{Matter, engine::YAML};
use rust_blog_domain::{CONTENT_INDEX_FILE, PostMetadata};

fn parse(input: &str) -> Result<(PostMetadata, String)> {
    let parsed = Matter::<YAML>::new().parse::<PostMetadata>(input)?;
    let metadata = parsed.data.context("missing YAML frontmatter")?;
    metadata.validate().map_err(|err| anyhow!(err))?;
    ensure!(!parsed.content.trim().is_empty(), "empty post body");
    Ok((metadata, parsed.content))
}

fn collect(mut sources: Vec<PathBuf>) -> Result<Vec<(PostMetadata, String)>> {
    sources.sort();
    let mut posts = Vec::new();
    let mut seen = BTreeMap::new();
    for path in sources {
        let (meta, markdown) = fs::read_to_string(&path)
            .map_err(anyhow::Error::from)
            .and_then(|input| parse(&input))
            .with_context(|| path.display().to_string())?;
        if let Some(first) = seen.insert(meta.slug.clone(), path.clone()) {
            anyhow::bail!(
                "duplicate slug '{}' in {} and {}",
                meta.slug,
                first.display(),
                path.display()
            );
        }
        posts.push((meta, markdown));
    }
    posts.sort_by(|(a, _), (b, _)| b.date.cmp(&a.date).then(a.slug.cmp(&b.slug)));
    Ok(posts)
}

pub fn build(output: &Path, sources: Vec<PathBuf>) -> Result<()> {
    let posts = collect(sources)?;
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    let highlighter = SyntectAdapter::new(Some("base16-ocean.dark"));
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&highlighter);

    fs::create_dir_all(output)?;
    let mut index = Vec::with_capacity(posts.len());
    for (meta, markdown) in posts {
        let html = markdown_to_html_with_plugins(&markdown, &options, &plugins);
        ensure!(!html.trim().is_empty(), "empty rendered post '{}'", meta.slug);
        fs::write(output.join(format!("{}.html", meta.slug)), html)?;
        index.push(meta);
    }
    let encoded = bincode_next::serde::encode_to_vec(index, bincode_next::config::standard())?;
    fs::write(output.join(CONTENT_INDEX_FILE), encoded)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: &str = "---\nslug: first\ntitle: First\ndate: 2026-01-01\ntags: [rust]\nsummary: Test\n---\n## Hello\n";

    #[test]
    fn malformed_frontmatter_fails() {
        assert!(parse(POST).is_ok());
        for bad in [
            "no header".to_owned(),
            POST.replace("first", "../foo"),
            POST.replace("2026-01-01", "tomorrow"),
            POST.replace("[rust]", "[]"),
            POST.replace("summary:", "typo:"),
            POST.replace("## Hello", " "),
        ] {
            assert!(parse(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn duplicate_and_output_order_are_independent_of_input_order() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("blog-content-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let a = dir.join("a.md");
        let b = dir.join("b.md");
        fs::write(&a, POST)?;
        fs::write(&b, POST)?;
        let forward = vec![a.clone(), b.clone()];
        let reverse = vec![b.clone(), a.clone()];
        let err = collect(forward.clone()).unwrap_err().to_string();
        assert!(err.contains("duplicate slug 'first'"));
        assert_eq!(err, collect(reverse.clone()).unwrap_err().to_string());
        fs::write(&a, POST.replace("first", "second"))?;
        assert_eq!(collect(forward.clone())?[0].0.slug, "first");
        fs::write(&a, POST.replace("first", "second").replace("2026", "2027"))?;
        assert_eq!(collect(forward.clone())?[0].0.slug, "second");
        fs::write(&b, format!("{POST}\n```rust\nfn main() {{}}\n```\n\n<script>raw()</script>"))?;
        build(&dir, forward)?;
        let html = fs::read_to_string(dir.join("first.html"))?;
        assert!(html.contains("<span") && !html.contains("<script>"));
        let index = fs::read(dir.join(CONTENT_INDEX_FILE))?;
        build(&dir, reverse)?;
        assert_eq!(index, fs::read(dir.join(CONTENT_INDEX_FILE))?);
        assert_eq!(html, fs::read_to_string(dir.join("first.html"))?);
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
