const { test, expect } = require("@playwright/test");
const { spawn, spawnSync } = require("node:child_process");
const { once } = require("node:events");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

test("only the private tab reloads a selected draft and survives invalid edits", async ({ page }) => {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "blog-preview-"));
  const root = path.join(home, "checkout");
  const drafts = path.join(home, ".local/share/rust-blog/drafts");
  for (const dir of ["crates", "content/posts", "frontend", "bazel-bin/frontend"]) {
    fs.mkdirSync(path.join(root, dir), { recursive: true });
  }
  fs.mkdirSync(drafts, { recursive: true });
  fs.copyFileSync("frontend/blog.css", path.join(root, "bazel-bin/frontend/blog.css"));
  const article = path.join(drafts, "example.md");
  const text = "---\nslug: example\ntitle: Example\ndate: 2026-01-01\ntags: [rust]\nsummary: Test\n---\n";
  fs.writeFileSync(article, text + "First version");
  fs.writeFileSync(path.join(drafts, "other.md"), "invalid and unrelated");
  const child = spawn(path.resolve("crates/tooling/blog/bin"), ["preview"], {
    cwd: root, env: { ...process.env, HOME: home, SLUG: "example", RUST_BLOG_PREVIEW_PORT: "0",
      BLOG_BIND_ADDR: "0.0.0.0" },
  });
  let output = "";
  child.stdout.on("data", data => output += data);
  let errors = "";
  child.stderr.on("data", data => errors += data);
  try {
    await expect.poll(() => output).toContain("Local preview only");
    const url = output.match(/http:\/\/127\.0\.0\.1:\d+\/__draft\/[a-f0-9]{32}/)[0];
    const main = await page.goto(url);
    expect(main.headers()["cache-control"]).toBe("no-store");
    expect(main.headers()["referrer-policy"]).toBe("no-referrer");
    await expect(page.locator(".prose")).toContainText("First version");
    for (const pathname of ["/", "/tags", "/rss.xml", "/posts/example"]) {
      const response = await page.request.get(new URL(pathname, url).href);
      expect(await response.text()).not.toContain("Example");
    }
    fs.writeFileSync(article, "unfinished");
    await expect.poll(() => errors).toContain("Keeping previous preview");
    await expect(page.locator(".prose")).toContainText("First version");
    fs.writeFileSync(article + ".tmp", text + "Second version");
    fs.renameSync(article + ".tmp", article);
    await expect(page.locator(".prose")).toContainText("Second version");
    fs.unlinkSync(article);
    await expect(page.locator("h1")).toContainText("Page not found");
  } finally {
    if (child.exitCode === null && child.signalCode === null) {
      const exited = once(child, "exit");
      child.kill();
      await exited;
    }
    fs.rmSync(home, { recursive: true, force: true });
  }
});

test("only manual promotion makes an independent post in the checkout", () => {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), "blog-write-"));
  try {
    const root = path.join(home, "checkout");
    const posts = path.join(root, "content/posts");
    fs.mkdirSync(posts, { recursive: true });
    const draft = path.join(home, ".local/share/rust-blog/drafts/example.md");
    const post = path.join(posts, "example.md");
    const run = action => spawnSync(path.resolve("crates/tooling/blog/bin"), [action], {
      cwd: root, env: { ...process.env, HOME: home, SLUG: "example" },
    }).status;
    expect(run("new")).toBe(0);
    expect(run("publish")).not.toBe(0);
    expect(fs.readdirSync(posts)).toEqual([]);
    fs.writeFileSync(draft, fs.readFileSync(draft, "utf8")
      .replace("Untitled draft", "Reviewed")
      .replace("Write a summary before publishing.", "Ready to read.")
      .replace("Write your post here.", "Published version"));
    expect(run("publish")).toBe(0);
    expect(fs.readFileSync(draft, "utf8")).toContain("Published version");
    fs.writeFileSync(draft, "A later private edit");
    expect(fs.readFileSync(post, "utf8")).toContain("Published version");
    expect(fs.readdirSync(posts)).toEqual(["example.md"]);
  } finally {
    fs.rmSync(home, { recursive: true, force: true });
  }
});
