---
title: "Bazel 为什么没发现我改了文章？"
slug: bazel-inputs
date: 2026-05-08
tags: [bazel, markdown]
summary: "一次看似失效的构建缓存，背后是 Markdown 文件没有被声明为输入。用一个小实验验证修复。"
---

有一种很容易让人怀疑缓存的现象。你把文章标题改了，在本地重新运行构建命令，一秒钟就结束了。打开页面，旧标题还在。

先别急着清空缓存。可以先问一个更容易验证的问题，负责渲染文章的那条构建动作，看得见我们改过的文件吗？

## 工作目录里的文件从哪里来

如果工具自己扫描 `content/posts`，在仓库根目录手动执行时通常会得到正确的结果。换到沙箱里，工具能看到的文件由构建规则决定。少声明了一个输入，就可能遇到文件不存在，或者旧结果被继续复用。

在这个博客里，我把公开文章集合写进了 `content/BUILD.bazel`。

```python
filegroup(
    name = "posts",
    srcs = glob(["posts/*.md"]),
)
```

下一步很重要。需要把它接到真正运行编译器的动作上。单独定义一个 `filegroup` 不会自动让其他目标依赖它。

```python
run_binary(
    name = "published",
    srcs = [":posts"],
    tool = "//crates/content-build:bin",
    args = [
        "$(RULEDIR)/published_posts",
        "$(locations :posts)",
    ],
    out_dirs = ["published_posts"],
)
```

`srcs` 声明了依赖，`args` 告诉工具要读哪些路径。工具不必猜测当前工作目录，也不会误把隔壁的草稿编译进去。

## 做一个对照实验

连续两次执行同一条命令，第二次应当可以复用结果。

```sh
bazel build //content:published
bazel aquery 'inputs(".*[.]md", //content:published)'
```

然后只改一篇公开文章，再看构建动作是否重新执行。最后在 `content/drafts` 里写一个相同后缀的文件。它不在上面的匹配范围内，公开索引应当保持不变。

这个实验比一次全量重建更有用。它同时确认了两件事，应该更新的文章能更新，没准备发布的草稿也不会意外出现。
