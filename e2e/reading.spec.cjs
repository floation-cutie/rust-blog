const { test, expect } = require("@playwright/test");

for (const [mode, width, javaScriptEnabled] of [
  ["desktop", 1280, true],
  ["mobile without JavaScript", 390, false],
]) {
  test.describe(mode, () => {
    test.use({ viewport: { width, height: 840 }, javaScriptEnabled });

    test("home → article → tag → related article → home", async ({ page }) => {
      await page.goto("/");
      const posts = page.locator(".posts h3 a");
      const links = await posts.evaluateAll(nodes => nodes.map(node => node.pathname));
      expect(links).toEqual(expect.arrayContaining([
        "/posts/axum-state", "/posts/markdown-pipeline", "/posts/bazel-inputs",
      ]));
      const dates = await page.locator(".posts time").allTextContents();
      expect(dates).toEqual([...dates].sort().reverse());
      await expect(page.locator(".hero")).toHaveCSS("display", "flex");
      await expect(page.locator("#theme")).toBeVisible({ visible: javaScriptEnabled });
      await page.locator('h3 a[href="/posts/axum-state"]').click();
      await expect(page.getByRole("heading", { level: 1 })).toContainText("Axum");
      await expect(page.locator("article .prose")).toContainText("shared ownership");
      await expect(page.locator("pre code span").first()).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);

      await page.locator('article a[href="/tags/rust"]').click();
      await expect(page).toHaveURL(/\/tags\/rust$/);
      await expect(page.getByRole("heading", { level: 1 })).toContainText("#rust");
      await expect(page.locator('a[href="/posts/bazel-inputs"]')).toHaveCount(0);
      await page.locator('h3 a[href="/posts/markdown-pipeline"]').click();
      await expect(page.locator("article")).toContainText("content.index.bin");
      await page.getByRole("link", { name: "返回首页" }).click();
      await expect(page).toHaveURL("/");
      await page.getByRole("link", { name: "全部标签" }).click();
      await page.locator('main a[href="/tags/bazel"]').click();
      await page.locator('h3 a[href="/posts/bazel-inputs"]').click();
      await expect(page.locator("article")).toContainText("bazel aquery");
    });
  });
}

test("theme persists across navigation and 404 pages link home", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "切换浅色主题" }).click();
  await page.getByRole("link", { name: "关于" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  for (const url of ["/posts/not-a-post", "/tags/absent"]) {
    const response = await page.goto(url);
    expect(response.status()).toBe(404);
    await page.getByRole("link", { name: "返回首页" }).click();
    await expect(page).toHaveURL("/");
  }
});

test("RSS is well-formed and links to the same posts", async ({ page, request }) => {
  await page.goto("/");
  const response = await request.get(await page.getByRole("link", { name: "订阅 RSS" }).getAttribute("href"));
  expect(response.ok()).toBeTruthy();
  expect(response.headers()["content-type"]).toContain("application/rss+xml");
  const feed = await page.evaluate(xml => {
    const doc = new DOMParser().parseFromString(xml, "application/xml");
    if (doc.querySelector("parsererror")) throw new Error("Malformed feed");
    return Array.from(doc.querySelectorAll('rss[version="2.0"] > channel > item'), item => ({
      title: item.querySelector("title").textContent,
      url: item.querySelector("link").textContent,
      date: new Date(item.querySelector("pubDate").textContent).toISOString().slice(0, 10),
    }));
  }, await response.text());
  const expected = await page.locator(".post-row").evaluateAll(rows => rows.slice(0, 20).map(row => ({
    title: row.querySelector("h3 a").textContent,
    url: row.querySelector("h3 a").href,
    date: row.querySelector("time").dateTime,
  })));
  expect(feed).toEqual(expected);
});
