---
title: "在 Axum 里共享状态，什么时候需要 Arc？"
slug: axum-state
date: 2026-06-12
tags: [rust, axum]
summary: "从博客首页的一次请求出发，看看 State 提取器克隆了什么，以及只读文章为什么可以省掉一把锁。"
---

假设博客有一百篇文章，服务启动时把它们全读进内存。现在有十个人同时打开首页，内存里会出现一千篇文章吗？

这取决于我们交给 `Router` 的状态长什么样。先看一个很容易写出来的版本。

## 一次 clone 到底复制多少数据

```rust
#[derive(Clone)]
struct AppState {
    posts: Vec<Post>,
}
```

当处理函数用 `State(state): State<AppState>` 拿到完整状态时，Axum 会克隆这个状态。在这个例子里，派生出来的 `Clone` 会复制向量，再逐个克隆里面的文章。如果文章用 `String` 保存渲染后的 HTML，正文也要跟着复制。

对于首页，这个代价尤其可惜。访客只想看标题和摘要，根本还没有点开正文。

## 把共享边界放到目录外面

这个博客在构建期把 Markdown 转成 HTML。服务启动后，所有人看到同一份文章目录，直到下一次发布。于是状态可以写成这样。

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

现在克隆的是共享指针。它会增加引用计数，文章内容仍然只有一份。把 `Arc` 放在整个列表外面还有一个好处，遍历时可以直接得到 `&Post`，无需为每篇文章单独维护引用计数。

## 那更新文章怎么办

在这里，发布一篇文章的动作是重新构建内容并重启本地服务。读者请求没有写入路径，所以也就没有需要互斥的临界区。`Arc` 解决的是多个所有者如何持有同一个值，内部可变性是另一个问题。

假如以后要支持热更新，我会先在请求路径之外建立一个新目录，等校验全部通过，再一次性替换旧目录。这样，已经开始的请求仍然能读完手里的旧版本，也不会看到一半新一半旧的文章。

回到开头的问题，十个人打开首页只需要共享同一份正文。下次看到一个派生了 `Clone` 的状态类型，可以沿着它的字段走一遍，看看复制在哪一层真正停下来。

延伸阅读 · [从 Markdown 到网页的构建过程](/posts/markdown-pipeline)
