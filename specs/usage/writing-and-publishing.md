# 写作与发布指南

只想记笔记时，创建草稿、开启预览、保存 Markdown 就够了。下次继续写，直接重新开启预览。准备分享时再转成文章。

## 命令速查

在含有 [Makefile](../../Makefile) 的项目根目录运行命令。下文以 `rust-ownership` 为例，请换成自己的文章标识。第一次构建需要联网下载工具和依赖，参见[本地运行说明](../../README.md#read-locally)。

| 我想做什么 | 运行什么 | 去哪里看 |
| --- | --- | --- |
| 新建私人草稿 | `make new SLUG=rust-ownership` | 终端打印的 Markdown 文件路径 |
| 边写边看草稿 | `make preview SLUG=rust-ownership` | 终端打印的完整私有链接，默认端口 8082 |
| 修改已有文章、检查首页和标签 | `make dev` | [本地博客](http://127.0.0.1:8081/) |
| 将草稿转成待审文章 | `make publish SLUG=rust-ownership` | `content/posts/rust-ownership.md`，仅本地副本 |
| 验收构建后的站点 | `bazel run //crates/web-server:bin` | [本地正式模式](http://127.0.0.1:8080/)，无热更新 |
| 查看完整命令列表 | `make help` | 当前终端 |

## 第一次写作

### 草稿到底存在哪里？

| 目录 | 用途 |
| --- | --- |
| `~/.local/share/rust-blog/drafts/` | 你自己的草稿目录。`make new` 在这里创建文件，`make preview` 和 `make publish` 从这里读取原稿。 |
| `content/drafts/` | 仓库保留的旧目录。`.gitkeep` 只用于保留目录，写作命令不会读取这里的笔记。 |
| `content/posts/` | 准备公开的文章。整站预览和正式构建都从这里读取 Markdown。 |

把原稿放在仓库外，可以避免误提交到公开的 GitHub 仓库。旧目录虽然由 [Git 忽略](../../.gitignore)，但强制添加仍能绕过忽略规则。每份新克隆的仓库执行一次 `make drafts-install`，在提交和推送时[拦截旧目录中的草稿](../../.ci/hooks/drafts.py)。已执行过 `make hooks-install` 可以跳过。

### 1. 创建并打开草稿

```sh
make new SLUG=rust-ownership
```

用你喜欢的 Markdown 编辑器打开终端打印的文件。安装了 VS Code 的 `code` 命令时，可以直接打开这篇草稿。

```sh
code ~/.local/share/rust-blog/drafts/rust-ownership.md
```

也可以在 macOS 上用 Finder 打开草稿目录，再选择编辑器。

```sh
open ~/.local/share/rust-blog/drafts/
```

草稿保存在本机、Git 仓库之外。关掉预览不会丢失已保存的修改。Git 不会备份这个目录，重要笔记请另行备份。

### 2. 开启实时预览

```sh
make preview SLUG=rust-ownership
```

打开终端中 `Local preview only` 后面的**完整链接**，保留其中的 `127.0.0.1`、端口和随机路径。链接只在本机本次会话中有效，请勿分享。直接访问 8082 的首页、标签、常规文章地址或 RSS 都看不到这份私人草稿。

保持终端运行，在编辑器里保存文件（macOS 按 `Cmd+S`）。浏览器开启 JavaScript 后会自动刷新。可以把编辑器和浏览器并排放置，写完一小段就看排版，无需手动构建。

按 `Ctrl+C` 停止预览。下次继续写同一篇时，重新运行上面的 `make preview`，打开新链接即可。忘记文章标识时，运行 `ls ~/.local/share/rust-blog/drafts/`，取文件名去掉 `.md` 的部分。

### 3. 填写 Markdown

保留文件顶部两行 `---` 和中间的字段。替换模板里的标题、摘要和正文，例如下面这篇短文。

````markdown
---
title: "What moves when I assign a String?"
slug: rust-ownership
date: 2026-06-12
tags: [rust, ownership]
summary: "A small experiment with two variables and one String."
---

## Move a String

```rust
let first = String::from("hello");
let second = first;
println!("{second}");
```

## Try a borrow

Change the second line to `let second = &first;`.
Now both names can be used to print the same string.
````

- `title` 会成为文章大标题，`summary` 用于文章列表。正文从 `##` 开始，用 `###` 表示小节。两级标题合计至少两个时，文章页会自动生成目录。
- `slug` 决定网址中的文章标识，必须唯一，并与草稿文件名一致。本文的文章路径是 `/posts/rust-ownership`。
- `tags` 至少填写一个标签，不能重复。标识和标签都用小写英文字母、数字，词间可加单个连字符。
- `date` 使用有效的 `YYYY-MM-DD` 日期。新建时会自动填写，转稿时副本会使用本机当天的日期。
