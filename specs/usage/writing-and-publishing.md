# 写作与发布指南

只想记笔记时，创建草稿、开启预览、保存 Markdown 就够了。下次继续写，直接重新开启预览。准备分享时再转成文章。

## 命令速查

在含有 [Makefile](../../Makefile) 的项目根目录运行命令。下文以 `rust-ownership` 为例，请换成自己的文章标识。第一次构建需要联网下载工具和依赖，参见[本地运行说明](../../README.md#read-locally)。

| 我想做什么 | 运行什么 | 去哪里看 |
| --- | --- | --- |
| 新建私人草稿 | `make new SLUG=rust-ownership` | `content/drafts/rust-ownership.md` |
| 边写边看草稿 | `make preview SLUG=rust-ownership` | 终端打印的完整私有链接，默认端口 8082 |
| 修改已有文章、检查首页和标签 | `make dev` | [本地博客](http://127.0.0.1:8081/) |
| 将草稿转成待审文章 | `make publish SLUG=rust-ownership` | `content/posts/rust-ownership.md`，仅本地副本 |
| 验收构建后的站点 | `bazel run //crates/web-server:bin` | [本地正式模式](http://127.0.0.1:8080/)，无热更新 |
| 查看完整命令列表 | `make help` | 当前终端 |

## 第一次写作

### 在 VS Code 中直接写笔记

用 VS Code 打开 `rust-blog` 文件夹，在“终端 → 新建终端”中运行命令。在左侧资源管理器展开 `content`，日常写作使用 `drafts`，准备公开后才编辑 `posts`。

| 目录 | 用途 |
| --- | --- |
| `content/drafts/` | 当前项目中的私人笔记。新草稿默认放在这里，Git 只跟踪 `.gitkeep` 占位文件。 |
| `content/posts/` | 准备公开的文章。整站预览和正式构建都从这里读取 Markdown。 |
| `~/.local/share/rust-blog/drafts/` | 旧版草稿。已有笔记仍可预览和转稿，工具不会自动搬迁。 |

每份新克隆的仓库执行一次 `make drafts-install`。已执行过 `make hooks-install` 可以跳过。项目的 [Git 忽略规则](../../.gitignore) 让普通提交跳过草稿，[本地钩子](../../.ci/hooks/drafts.py) 在提交和推送时拦截强制添加的草稿。不要绕过检查。

### 1. 创建并打开草稿

```sh
make new SLUG=rust-ownership
```

点击左侧的 `content/drafts/rust-ownership.md`。安装了 VS Code 的 `code` 命令时，也可以从终端在当前窗口打开它。

```sh
code -r content/drafts/rust-ownership.md
```

想确认文件确实被 Git 忽略，可以运行下面的命令。输出应包含 `.gitignore` 和 `/content/drafts/`。如果没有输出，先检查忽略规则和 Git 暂存区再继续。

```sh
git check-ignore -v content/drafts/rust-ownership.md
```

**Git 不会备份草稿。** 关闭预览不会丢失已保存的修改，但删除项目目录或清理被 Git 忽略的文件会丢失笔记。重要笔记请单独备份。开启多个工作区时，请回到创建草稿的那一份项目中写作。

### 2. 开启实时预览

```sh
make preview SLUG=rust-ownership
```

打开终端中 `Local preview only` 后面的**完整链接**，保留其中的 `127.0.0.1`、端口和随机路径。链接只在本机本次会话中有效，请勿分享。直接访问 8082 的首页、标签、常规文章地址或 RSS 都看不到这份私人草稿。

保持终端运行，在编辑器里保存文件（macOS 按 `Cmd+S`）。浏览器开启 JavaScript 后会自动刷新。可以把编辑器和浏览器并排放置，写完一小段就看排版，无需手动构建。

按 `Ctrl+C` 停止预览。下次继续写同一篇时，重新运行上面的 `make preview`，打开新链接即可。忘记文章标识时，查看 `content/drafts/` 下的文件名，去掉 `.md` 即可。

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

## 从私人草稿转成文章

**只记私人笔记可以在这里停下。** 准备分享时，先检查正文、摘要、代码和链接中有没有私人信息。若只是修改已有文章，跳过转稿，直接编辑 `content/posts/` 下的文件。

### 1. 为这篇文章创建分支

在另一个终端进入项目根目录，运行 `git status -sb`。建议从已同步、没有其他改动的 `master` 开始。每篇新文章只需创建一次分支。

```sh
git switch -c post/rust-ownership
```

### 2. 生成待审副本

```sh
make publish SLUG=rust-ownership
```

命令会校验草稿，在 `content/posts/rust-ownership.md` 创建独立副本。它保留私人原稿，不会自动暂存、提交、推送或部署。转稿后即使两份文件同名，修改其中一份也不会同步到另一份。

### 3. 预览整站

```sh
make dev
```

打开 [8081 首页](http://127.0.0.1:8081/)。这里会显示本地 `content/posts/` 中的文章，包括还没提交到 Git 的新文章。已经启动 `make dev` 时，保存修改后直接看浏览器即可。

- 检查首页的标题、摘要和日期。打开[示例文章](http://127.0.0.1:8081/posts/rust-ownership)，查看目录、代码高亮与正文。
- 点击标签检查文章归类。按上面的示例填写时，可直接查看 [Ownership 标签页](http://127.0.0.1:8081/tags/ownership)。[RSS](http://127.0.0.1:8081/rss.xml) 包含最近 20 篇文章，可手动刷新查看。
- 对照原稿时，保留另一个终端的 `make preview` 和 8082 私有链接。要修改待发布版本，编辑 `content/posts/rust-ownership.md` 并看 8081 页面。

## 构建与发布前检查

写作时预览工具会自动处理保存的修改。需要验证正式构建时，在空闲终端按需选择下面的命令。

| 目的 | 命令 | 如何检查结果 |
| --- | --- | --- |
| 只构建文章 | `bazel build //content:published` | 成功后在 `bazel-bin/content/published_posts/` 查看索引和 HTML 片段。修改时请编辑 Markdown 源文件。 |
| 查看构建后的整站 | `bazel run //crates/web-server:bin` | 访问 [8080 首页](http://127.0.0.1:8080/)。修改后按 `Ctrl+C` 停止，再运行同一条命令。 |
| 检查项目质量 | `make check` | 查看终端中的格式、拼写和其他检查结果。 |
| 完整构建和测试 | `make build-local` 或 `make build` | 前者使用开发配置，后者使用 CI 配置。 |
| 验证桌面和手机阅读流程 | 首次运行 `make browser-install`，之后运行 `make e2e` | 查看浏览器自动化测试结果。 |
| 构建部署镜像 | `make image` | 生成本地 Linux 镜像。日常投稿无需手动构建镜像。 |

## 提交文章并发起 PR

**仓库是公开的，推送分支后别人就能读到文章，即使 PR 还没合并。** 草稿保护无法识别正文中的私人内容。先检查所在分支和待提交的全部差异。

```sh
git status -sb
git add -- content/posts/rust-ownership.md
git diff --cached
```

确认只有准备公开的文章后再提交并推送。若沿用其他分支，请替换示例分支名。

```sh
git commit -m "post: explain how assigning a String moves ownership"
git push -u origin post/rust-ownership
```

在 GitHub 上从文章分支向 `master` 发起 PR。检查 CI 结果和文章差异，审阅通过后合并。符合条件的合并会触发[镜像发布和私有部署](../../ops/deploy/README.md)。公网访问还取决于[上线验收](../../SPEC.zh-CN.md)。

## 常见问题

| 遇到的问题 | 如何处理 |
| --- | --- |
| 保存后仍看到旧内容 | 检查预览终端是否运行、浏览器是否允许 JavaScript，以及正在编辑的文件是否对应当前页面。8080 不会自动刷新。 |
| 终端提示 `Keeping previous preview` | 预览保留了上一次成功的版本。根据终端提示修正文件头、日期、标签或正文，再保存。 |
| 草稿链接打不开 | 使用当前终端打印的新链接，包括随机路径。不要把 `127.0.0.1` 改成 `localhost`。 |
| 端口被占用 | 用 `Ctrl+C` 停掉旧预览，或运行 `RUST_BLOG_PREVIEW_PORT=8091 make dev`。同时预览另一篇草稿可用 `RUST_BLOG_PREVIEW_PORT=8092 make preview SLUG=another-post`，换成已有的草稿标识。 |
| 转稿提示占位文字或标识不匹配 | 替换模板里的标题、摘要和正文。检查文件名、`slug` 和命令中的 `SLUG` 是否一致。 |
| 新旧目录都有同名草稿 | 先比较内容并备份，再将其中一份改名并同步修改它的 `slug`。工具遇到同名原稿会停止，避免误发。 |
| 同名文章已存在 | `make publish` 不覆盖已有文件。修订时直接编辑 `content/posts/` 中的文章，新文章请另选唯一标识。 |
| 转稿提示跨文件系统错误 | 草稿目录和项目目录需要位于同一文件系统。检查项目是否放在另一个磁盘或挂载卷上。 |
