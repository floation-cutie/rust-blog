use std::{
    collections::BTreeMap,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, anyhow, ensure};
use comrak::{
    Anchorizer, Arena, Node, Options, format_html_with_plugins, html, nodes::NodeValue,
    options::Plugins, parse_document, plugins::syntect::SyntectAdapterBuilder,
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

const SECTION_PREFIX: &str = "section-";

fn contents(root: Node<'_>) -> Result<String> {
    let mut ids = Anchorizer::new();
    let mut links = String::new();
    let mut count = 0;
    for node in root.descendants() {
        let NodeValue::Heading(heading) = &node.data().value else { continue };
        let title = node.collect_text();
        // Every heading consumes an ID in Comrak, including levels omitted from the list.
        let id = ids.anchorize(&title);
        if !(2..=3).contains(&heading.level) || title.trim().is_empty() {
            continue;
        }
        write!(links, r##"<li data-level="{}"><a href="#{SECTION_PREFIX}{id}">"##, heading.level)?;
        html::escape(&mut links, &title)?;
        links.push_str("</a></li>\n");
        count += 1;
    }
    if count < 2 {
        return Ok(String::new());
    }
    Ok(format!(
        r#"<nav aria-label="Contents" class="toc"><details>
<summary>Contents</summary><ol>{links}</ol>
</details></nav>
"#
    ))
}

/// Feed the same validated, ordered HTML to the release writer or an in-memory preview.
pub fn render(
    sources: Vec<PathBuf>,
    mut emit: impl FnMut(PostMetadata, String) -> Result<()>,
) -> Result<()> {
    let posts = collect(sources)?;
    let mut options = Options::default();
    options.extension.header_id_prefix = Some(SECTION_PREFIX.into());
    options.extension.header_id_prefix_in_href = true;
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    // Keep syntax scopes separate from page classes (e.g. "meta") and let CSS
    // choose readable colors for the reader's current theme.
    let highlighter = SyntectAdapterBuilder::new().css_with_class_prefix("syn-").build();
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&highlighter);

    for (meta, markdown) in posts {
        let arena = Arena::new();
        let root = parse_document(&arena, &markdown, &options);
        let mut body = String::new();
        format_html_with_plugins(root, &options, &mut body, &plugins)?;
        ensure!(!body.trim().is_empty(), "empty rendered post '{}'", meta.slug);
        let html = format!(r#"{}<div class="prose">{body}</div>"#, contents(root)?);
        emit(meta, html)?;
    }
    Ok(())
}

pub fn build(output: &Path, sources: Vec<PathBuf>) -> Result<()> {
    fs::create_dir_all(output)?;
    let mut index = Vec::with_capacity(sources.len());
    render(sources, |meta, html| {
        fs::write(output.join(format!("{}.html", meta.slug)), html)?;
        index.push(meta);
        Ok(())
    })?;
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
    fn contents_escapes_text_and_links_to_unique_section_ids() -> Result<()> {
        let mut options = Options::default();
        options.extension.header_id_prefix = Some(SECTION_PREFIX.into());
        let arena = Arena::new();
        let root = parse_document(&arena, "## One", &options);
        assert!(contents(root)?.is_empty());

        let root =
            parse_document(&arena, "## A & `<B>`\n#### Repeat\n### Repeat\n## Repeat", &options);
        let nav = contents(root)?;
        let mut body = String::new();
        comrak::format_html(root, &options, &mut body)?;
        assert!(nav.contains("A &amp; &lt;B&gt;"));
        assert_eq!(nav.matches("<li ").count(), 3);
        for id in ["section-a--b", "section-repeat-1", "section-repeat-2"] {
            assert!(nav.contains(&format!(r##"href="#{id}""##)));
            assert!(body.contains(&format!(r#"id="{id}""#)));
        }
        Ok(())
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
        assert!(html.starts_with(r#"<div class="prose">"#));
        assert!(html.contains(r#"<span class="syn-"#));
        assert!(!html.contains("style=") && !html.contains("<script>"));
        let mut preview = Vec::new();
        render(reverse.clone(), |meta, body| {
            preview.push((meta.slug, body));
            Ok(())
        })?;
        assert_eq!(preview[0], ("second".into(), fs::read_to_string(dir.join("second.html"))?));
        assert_eq!(preview[1], ("first".into(), html.clone()));
        let index = fs::read(dir.join(CONTENT_INDEX_FILE))?;
        build(&dir, reverse)?;
        assert_eq!(index, fs::read(dir.join(CONTENT_INDEX_FILE))?);
        assert_eq!(html, fs::read_to_string(dir.join("first.html"))?);
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
