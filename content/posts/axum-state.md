---
title: "When does shared state in Axum need Arc?"
slug: axum-state
date: 2026-06-12
tags: [rust, axum]
summary: "I traced what Axum clones on a request to the home page and found a way to share the entire post catalog without a lock."
---

Suppose this blog has a hundred posts. The server reads all of them into memory at startup. If ten people open the home page at once, do we end up with a thousand copies of article bodies that nobody has asked to read?

The answer depends on a small detail in the state I give to the router.

## The cost of a clone

Here’s the first version I’d be tempted to write.

```rust
#[derive(Clone)]
struct AppState {
    posts: Vec<Post>,
}
```

When a handler asks for the full state with `State(state): State<AppState>`, Axum gives it a clone. The derived `Clone` implementation follows the fields of `AppState`. Cloning the vector clones each `Post`, and each post owns a `String` containing its rendered HTML. The clone copies those bytes too.

That’s an expensive way to get a list of titles and summaries. Even a handler that only calls `state.posts.len()` pays for every paragraph and code block.

## Sharing the catalog

All the posts have the same lifetime here. I publish them together, load them together and keep them around until the server stops. That makes the whole catalog a good unit of shared ownership.

Here’s a small example that makes the cost of counting posts easier to see.

```rust
use std::sync::Arc;

use axum::{Router, extract::State, routing::get};

#[derive(Clone)]
struct AppState {
    posts: Arc<[Post]>,
}

async fn count(State(state): State<AppState>) -> String {
    state.posts.len().to_string()
}

fn app(posts: Vec<Post>) -> Router {
    Router::new()
        .route("/count", get(count))
        .with_state(AppState { posts: posts.into() })
}
```

Cloning the state now increments a single reference count. The ten handlers can all read the same hundred posts. I can still iterate over the slice and borrow each article as a `&Post`.

The distinction between `Arc<[Post]>` and `Vec<Arc<Post>>` matters here. Cloning the latter still allocates a vector and increments a reference count for every post. I’d consider that arrangement if a handler needed to keep one article alive after dropping the catalog.

In the blog itself I put the `Arc` around the repository. The application gets the same borrowing model through a method that returns `&[Post]`.

## Publishing a new version

For now I rebuild the content and restart the server when I publish. No request can modify the catalog, so there’s no write to coordinate with readers. The `Arc` lets several handlers own the same data. A lock would solve a different problem.

If I wanted live updates, I’d build and validate a replacement catalog in the background, then swap it in as a single operation. Each request could hold on to the version it started with. A reader would never get a new title paired with an old article body in the same response.

When I see `#[derive(Clone)]` on a state type, I like to follow the fields until I can say exactly where the copying stops.

[Compiling Markdown at build time](/posts/markdown-pipeline) describes how the catalog gets built.
