---
title: "Compiling Markdown at build time"
slug: markdown-pipeline
date: 2026-05-26
tags: [rust, markdown]
summary: "A small Rust compiler validates each post, highlights its code and writes a reproducible index. The server reads the result once at startup."
---

There’s a line of Rust in this post that I’d like to highlight exactly once. It will look the same to the first reader and the thousandth. Why should either of them have to wait for the syntax highlighter?

I split the work between two programs. The content compiler reads Markdown when I build the blog. The web server reads the compiled files when it starts. The part that took some thought was deciding what those two programs should agree on.

## A stable address

I want to be able to rename a file in my editor without breaking a link someone has bookmarked. So the address of a post lives in the YAML header at the top of the file.

```yaml
---
title: "Notes on a Rust build"
slug: rust-build-notes
date: 2026-05-26
tags: [rust, bazel]
summary: "Tracing an unexpected cache hit in a Rust build."
---
```

The slug gives me both the URL `/posts/rust-build-notes` and the output file `rust-build-notes.html`. The compiler accepts lowercase ASCII letters and digits, with single hyphens between groups.

That leaves one more question. What if I copy a post to start a new one and forget to change the slug? If both posts wrote to the same path, whichever file the compiler happened to read last would win. I check for duplicates before writing any HTML and report both source paths in the error.

## Two posts on the same day

The home page lists the newest posts first. When two posts share a date, the slug breaks the tie. Each entry in the compiler pairs the metadata with the Markdown body, so the comparison only needs the first half of each pair.

```rust
posts.sort_by(|(a, _), (b, _)| {
    b.date.cmp(&a.date).then(a.slug.cmp(&b.slug))
});
```

The dates here are strings. Lexicographic order agrees with calendar order for the zero-padded `YYYY-MM-DD` format. Drop the padding and `2026-2-01` sorts ahead of `2026-10-01` in descending order.

I also want the compiler to reject `2026-02-30`. It’s exactly ten characters long and would sort quite happily between February and March. Parsing each date before sorting catches both mistakes.

## What the server reads

The compiler creates one Syntect highlighter and passes it to Comrak for every article. It writes two kinds of files.

- `content.index.bin` contains the ordered metadata for every post, including the slug, title, date, summary and tags.
- `<slug>.html` contains the rendered body of one post, including the highlighted code.

That separation lets me change the page footer in a template without sending a single line of Rust through the highlighter again.

My favorite test of this arrangement is to build the same posts twice, reversing the input list on the second run. The test compares the two indexes byte for byte and checks a rendered fragment as well. If the order I hand files to the compiler ever leaks into the published blog, I want to find out before a reader does.

I wrote about the other side of this process in [Why Bazel missed a change to my post](/posts/bazel-inputs).
