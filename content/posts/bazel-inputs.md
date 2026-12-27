---
title: "Why Bazel missed a change to my post"
slug: bazel-inputs
date: 2026-05-08
tags: [bazel, markdown]
summary: "A stale title led me to inspect the Markdown inputs to a Bazel action. A draft gave me a way to check the fix in both directions."
---

I changed a post title, rebuilt the blog and opened the page. The build took about a second. The old title was still there.

My first instinct was to clear the cache. Before doing that, I wanted to know whether Bazel could see any reason to run the content compiler again.

## What the compiler can see

Run a program from the root of the repository and it can scan `content/posts` for Markdown files. It’s easy to come away from that experiment thinking the compiler has all the information it needs.

Bazel has a separate decision to make before the program even starts. Can it reuse the output of an earlier run? A file the tool discovers on its own may be missing from the sandbox. Even if the tool can read it, a change to an undeclared file can leave Bazel’s view of the inputs unchanged.

I started by naming the set of published posts in `content/BUILD.bazel`.

```python
filegroup(
    name = "posts",
    srcs = glob(["posts/*.md"]),
)
```

A `filegroup` gives me a label. I still need to connect it to the action that runs the compiler.

```python
run_binary(
    name = "published",
    srcs = [":posts"],
    args = [
        "$(RULEDIR)/published_posts",
        "$(locations :posts)",
    ],
    out_dirs = ["published_posts"],
    tool = "//crates/content-build:bin",
)
```

The label `:posts` appears twice for a reason. In `srcs` it tells Bazel which files the action depends on. In `args` the `$(locations :posts)` expression passes those paths to the compiler. The tool can now work through a list of files without guessing where it should look for them.

## A draft as a control

I can inspect the action graph with `bazel aquery` and look for actions with Markdown inputs.

```sh
bazel build //content:published
bazel aquery 'inputs(".*[.]md", //content:published)'
```

With the files unchanged, a second build should be able to reuse the first result. Then I make two edits, building after each one.

1. Change the title of a published post. The compiler should run again and the new title should appear in the index.
2. Add a Markdown file under `content/drafts`. The glob covers only `posts/*.md`, so the published index should stay byte for byte the same.

I check the build output directly because the running server keeps its own copy of the catalog in memory. To see the new title in the browser I also need to restart it.

A clean build could have hidden the missing dependency. The second edit checks a promise I care about just as much as seeing the new title. I can keep drafts in the same repository without publishing a half-finished post.
