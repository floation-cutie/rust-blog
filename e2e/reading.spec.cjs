const { test, expect } = require("@playwright/test");

for (const [mode, width, javaScriptEnabled] of [
  ["desktop", 1280, true],
  ["mobile without JavaScript", 390, false],
]) {
  test.describe(mode, () => {
    test.use({ viewport: { width, height: 840 }, javaScriptEnabled });

    test("the optional filing link is centered on the homepage only", async ({ page }, info) => {
      const { feedServer, testFiling } = info.config.metadata;
      const filing = page.locator('footer a[href="https://beian.miit.gov.cn/"]');
      await page.goto("/");
      await expect(filing).toHaveCount(0);

      await page.goto(feedServer);
      await expect(filing).toHaveText(testFiling);
      const link = await filing.boundingBox();
      const footer = await page.locator("footer").boundingBox();
      const offset = link.x + link.width / 2 - (footer.x + footer.width / 2);
      expect(Math.abs(offset)).toBeLessThan(1);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
      await page.getByRole("link", { name: "Back to top" }).click();
      await expect(page).toHaveURL(feedServer + "/#top");
      await page.goto(feedServer + "/tags");
      await expect(filing).toHaveCount(0);
    });

    test("home → article → tag → related article → home", async ({ page }) => {
      await page.goto("/");
      const posts = page.locator(".posts h2 a");
      const links = await posts.evaluateAll(nodes => nodes.map(node => node.pathname));
      expect(links).toEqual(expect.arrayContaining([
        "/posts/axum-state", "/posts/markdown-pipeline", "/posts/bazel-inputs",
      ]));
      const dates = await page.locator(".posts time").evaluateAll(nodes => nodes.map(node => node.dateTime));
      expect(dates).toEqual([...dates].sort().reverse());
      await expect(page.locator("html")).toHaveAttribute("lang", "en");
      await expect(page.locator(".brand svg")).toBeVisible();
      await expect(posts.first()).toBeInViewport();
      await expect(page.locator("#theme")).toBeVisible({ visible: javaScriptEnabled });
      const readAxum = page.locator('.more[href="/posts/axum-state"]');
      await expect(readAxum).toHaveAccessibleName(/Read more.*Axum/);
      await readAxum.click();
      await expect(page.getByRole("heading", { level: 1 })).toContainText("Axum");
      const author = page.locator('article a[rel="author"]');
      await expect(author).toHaveText("Wesley");
      await expect(author).toHaveAttribute("href", "/about");
      await expect(page.locator("article .prose")).toContainText("shared ownership");
      await expect(page.locator("pre code span").first()).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);

      await page.locator('article a[href="/tags/rust"]').click();
      await expect(page).toHaveURL(/\/tags\/rust$/);
      await expect(page.getByRole("heading", { level: 1 })).toContainText("Posts tagged Rust");
      await expect(page.locator('a[href="/posts/bazel-inputs"]')).toHaveCount(0);
      await page.locator('.archive a[href="/posts/markdown-pipeline"]').click();
      await expect(page.locator("article")).toContainText("content.index.bin");
      await page.getByRole("link", { name: "All posts" }).click();
      await expect(page).toHaveURL("/");
      await page.getByRole("link", { name: "Tags", exact: true }).click();
      await page.getByRole("link", { name: /^Bazel \(\d+\)$/ }).click();
      await expect(page).toHaveURL(/\/tags\/bazel$/);
      await page.locator('.archive a[href="/posts/bazel-inputs"]').click();
      await expect(page.locator("article")).toContainText("bazel aquery");
    });

    test("a bookmarked tag survives switching filters, Back and reload", async ({ page }) => {
      await page.goto("/tags/rust");
      const filters = page.getByRole("navigation", { name: "Filter by tag" });
      const current = filters.locator('[aria-current="page"]');
      await expect(current).toHaveAttribute("href", "/tags/rust");
      await filters.locator('a[href="/tags/axum"]').click();
      await expect(current).toHaveAttribute("href", "/tags/axum");
      await expect(page.locator('.archive a[href="/posts/axum-state"]')).toBeVisible();
      await filters.locator('a[href="/tags"]').click();
      await expect(current).toHaveAttribute("href", "/tags");
      await expect(page.locator(".archive-tags .selected")).toHaveCount(0);
      await page.goBack();
      await expect(page).toHaveURL("/tags/axum");
      await page.reload();
      await expect(current).toHaveAttribute("href", "/tags/axum");
      await expect(page.locator(".archive-tags .selected").first()).toHaveText("Axum");
    });

    test("section links open the intended heading and survive a reload", async ({ page }) => {
      await page.goto("/posts/axum-state");
      const contents = page.getByRole("navigation", { name: "Contents" });
      const section = page.locator("#section-sharing-the-catalog");
      await expect(contents.locator("details")).toHaveJSProperty("open", mode === "desktop");
      if (mode !== "desktop") await contents.locator("summary").click();
      await contents.getByRole("link", { name: "Sharing the catalog" }).click();
      await expect(page).toHaveURL(/#section-sharing-the-catalog$/);
      await expect(section).toBeInViewport();
      await page.reload();
      await expect(section).toBeInViewport();
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
    });
  });
}

test("All lists every post once and filters preserve catalog order", async ({ page }) => {
  await page.goto("/");
  const catalog = await page.locator(".post-row").evaluateAll(rows => rows.map(row => {
    const title = row.querySelector("h2 a");
    return {
      date: row.querySelector("time").dateTime, path: title.pathname, title: title.textContent,
      tags: Array.from(row.querySelectorAll(".meta a"), a => a.textContent),
    };
  }));
  await page.goto("/tags");
  const readArchive = () => page.locator(".archive li").evaluateAll(rows => rows.map(row => {
    const title = row.querySelector("a");
    return {
      date: row.querySelector("time").dateTime, path: title.pathname, title: title.textContent,
      tags: Array.from(row.querySelectorAll(".archive-tags span"), tag => tag.textContent),
    };
  }));
  expect(await readArchive()).toEqual(catalog);
  const filters = page.getByRole("navigation", { name: "Filter by tag" });
  const current = filters.locator('[aria-current="page"]');
  const labels = new Set(catalog.flatMap(post => post.tags));
  await expect(filters.getByRole("link")).toHaveCount(labels.size + 1);
  await expect(current).toHaveText(`All (${catalog.length})`);
  for (const tag of labels) {
    const matches = catalog.filter(post => post.tags.includes(tag));
    const path = "/tags/" + tag.toLowerCase();
    const link = filters.locator(`a[href="${path}"]`);
    await expect(link).toHaveText(`${tag} (${matches.length})`);
    await link.click();
    await expect(page).toHaveURL(path);
    await expect(current).toHaveAttribute("href", path);
    await expect(filters.locator('a[href="/tags"]')).toHaveText(`All (${catalog.length})`);
    expect(await readArchive(), tag).toEqual(matches);
  }
  await filters.locator('a[href="/tags"]').click();
  await expect(page).toHaveURL("/tags");
  expect(await readArchive()).toEqual(catalog);
});

test("contents stays beside the article and folds away on small screens", async ({ page }) => {
  await page.goto("/posts/axum-state");
  const toc = page.getByRole("navigation", { name: "Contents" });
  const prose = page.locator(".prose");
  for (const width of [1024, 1440, 1840]) {
    await page.setViewportSize({ width, height: 800 });
    const column = await prose.boundingBox();
    expect((await toc.boundingBox()).x).toBeGreaterThan(column.x + column.width);
    await page.evaluate(() => window.scrollTo(0, 900));
    await expect(toc.getByRole("link").last()).toBeInViewport();
  }
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(toc.locator("details")).toHaveJSProperty("open", false);
  await page.setViewportSize({ width: 1280, height: 800 });
  await expect(toc.locator("details")).toHaveJSProperty("open", true);
});

test("contents tracks scrolling, short final sections and reverse scrolling", async ({ page }) => {
  await page.setViewportSize({ width: 1840, height: 1162 });
  await page.goto("/posts/axum-state");
  const active = page.locator('.toc a[aria-current="location"]');
  const progress = page.locator(".reading-progress");
  await expect(active).toHaveText("The cost of a clone");
  await expect(progress).toHaveText("0% read");
  await page.locator("#section-sharing-the-catalog").evaluate(el => el.scrollIntoView());
  await expect(active).toHaveText("Sharing the catalog");
  await expect(progress).toHaveText(/^[1-9]\d?% read$/);
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  await expect(active).toHaveText("Publishing a new version");
  await expect(progress).toHaveText("100% read");
  await page.setViewportSize({ width: 1024, height: 205 });
  await page.locator("#section-publishing-a-new-version").evaluate(el => el.scrollIntoView());
  await expect(active).toBeInViewport({ ratio: 0.99 });
  await page.evaluate(() => window.scrollTo(0, 0));
  await expect(active).toHaveText("The cost of a clone");
  await expect(progress).toHaveText("0% read");
});

test("phone contents follows the reader and clears the destination heading", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/posts/axum-state");
  const summary = page.locator(".toc summary");
  await page.evaluate(() => window.scrollTo(0, 900));
  await expect(summary).toBeInViewport();
  await summary.click();
  await page.getByRole("link", { name: "Sharing the catalog", exact: true }).click();
  await expect(page.locator(".toc details")).toHaveJSProperty("open", false);
  const heading = page.locator("#section-sharing-the-catalog");
  await expect(heading).toBeInViewport();
  const bar = await summary.boundingBox();
  expect((await heading.boundingBox()).y).toBeGreaterThan(bar.y + bar.height);
  await summary.click();
  await expect(page.locator(".toc [aria-current]")).toHaveText("Sharing the catalog");
  await page.keyboard.press("Escape");
  await expect(summary).toBeFocused();
  await expect(page.locator(".toc details")).toHaveJSProperty("open", false);
});

test("the centered reading column grows from phone to wide desktop", async ({ page }) => {
  await page.goto("/");
  let previousWidth = 0;
  for (const width of [320, 390, 768, 1024, 1440, 1840]) {
    await page.setViewportSize({ width, height: 900 });
    const posts = await page.locator(".posts").boundingBox();
    const cat = await page.locator(".brand svg").boundingBox();
    const footer = await page.locator("footer").boundingBox();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
    expect(Math.abs(posts.x * 2 + posts.width - width)).toBeLessThan(1);
    expect(posts.width).toBeGreaterThan(previousWidth);
    expect(posts.width / width).toBeGreaterThan(0.65);
    expect(posts.x).toBeGreaterThanOrEqual(16);
    previousWidth = posts.width;
    expect(cat.x).toBeCloseTo(posts.x, 0);
    expect(cat.width).toBeLessThanOrEqual(36);
    expect(footer.x).toBeCloseTo(posts.x, 0);
    expect(footer.y - (posts.y + posts.height)).toBeLessThan(100);
  }
  await page.locator('.posts a[href="/tags/rust"]').first().click();
  await expect(page).toHaveURL(/\/tags\/rust$/);
  await page.getByRole("link", { name: "Wesley's Blog", exact: true }).click();
  await expect(page).toHaveURL("/");
});

test("every reading route reflows and preserves readable type", async ({ page }) => {
  await page.goto("/");
  const routes = await page.locator('.posts h2 a, .meta a').evaluateAll(
    links => links.map(link => link.pathname),
  );
  for (const path of new Set(["/", "/tags", "/about", "/missing", ...routes])) {
    const response = await page.goto(path);
    expect(response.status(), path).toBe(path === "/missing" ? 404 : 200);
    await expect(page).toHaveTitle(path === "/" ? "Wesley's Blog" : / · Wesley's Blog$/);
    await expect(page.locator('footer [lang="zh-CN"]')).toHaveText("Rust编程手记");
    await expect(page.locator("header, main").filter({ hasText: "Rust编程手记" })).toHaveCount(0);
    for (const width of [320, 390, 768, 1024, 1440, 1840]) {
      await page.setViewportSize({ width, height: 900 });
      const label = `${path} at ${width}px`;
      const layout = await page.evaluate(() => {
        const size = el => parseFloat(getComputedStyle(el).fontSize);
        const sizes = selector => Array.from(document.querySelectorAll(selector), size);
        const brand = document.querySelector(".brand");
        const heading = document.querySelector("main h1:not(.sr-only), main h2");
        const paragraph = document.querySelector(".prose p");
        return {
          width: document.documentElement.scrollWidth,
          offset: heading.getBoundingClientRect().left - brand.getBoundingClientRect().left,
          bodySizes: sizes(".post-row p, .prose p, .archive a"),
          codeSizes: sizes(".prose pre code"),
          lineEm: paragraph && paragraph.getBoundingClientRect().width / size(paragraph),
        };
      });
      expect(layout.width, label).toBe(width);
      expect(Math.abs(layout.offset), label).toBeLessThan(1);
      const minText = width >= 1440 ? 21 : 18;
      for (const size of layout.bodySizes) expect(size, label).toBeGreaterThanOrEqual(minText);
      for (const size of layout.codeSizes) expect(size, label).toBeGreaterThanOrEqual(16);
      if (layout.lineEm) expect(layout.lineEm, label).toBeLessThanOrEqual(40);
    }
  }
});

test("theme persists across navigation and 404 pages link home", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Switch to dark mode" }).click();
  await page.getByRole("link", { name: "About", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  for (const url of ["/posts/not-a-post", "/tags/absent"]) {
    const response = await page.goto(url);
    expect(response.status()).toBe(404);
    await page.getByRole("link", { name: "All posts" }).click();
    await expect(page).toHaveURL("/");
  }
});

async function readFeed(page, response) {
  expect(response.ok()).toBeTruthy();
  expect(response.headers()["content-type"]).toContain("application/rss+xml");
  return page.evaluate(xml => {
    const doc = new DOMParser().parseFromString(xml, "application/xml");
    if (doc.querySelector("parsererror")) throw new Error("Malformed feed");
    const channel = doc.querySelector('rss[version="2.0"] > channel');
    return {
      title: channel.querySelector(":scope > title").textContent,
      home: channel.querySelector(":scope > link").textContent,
      self: channel.querySelector('link[rel="self"]').getAttribute("href"),
      items: Array.from(channel.querySelectorAll("item"), item => ({
        title: item.querySelector("title").textContent,
        url: item.querySelector("link").textContent,
        guid: item.querySelector("guid").textContent,
        tags: Array.from(item.querySelectorAll("category"), tag => tag.textContent),
        date: new Date(item.querySelector("pubDate").textContent).toISOString().slice(0, 10),
      })),
    };
  }, await response.text());
}

for (const mode of ["local", "public"]) {
  test(`RSS links and GUIDs match published posts with a ${mode} origin`, async ({ page, request, baseURL }, info) => {
    const server = mode === "local" ? baseURL : info.config.metadata.feedServer;
    const origin = mode === "local" ? baseURL : "https://notes.example.org";
    await page.goto(server);
    const href = await page.getByRole("link", { name: "RSS feed" }).getAttribute("href");
    const response = await request.get(new URL(href, server).href, {
      headers: { "X-Forwarded-Host": "other.example.org" },
    });
    const feed = await readFeed(page, response);
    const items = await page.locator(".post-row").evaluateAll((rows, origin) => rows.slice(0, 20).map(row => {
      const link = row.querySelector("h2 a");
      const url = origin + link.pathname;
      return {
        title: link.textContent,
        url,
        guid: url,
        tags: Array.from(row.querySelectorAll(".meta a"), tag => tag.pathname.split("/").pop()),
        date: row.querySelector("time").dateTime,
      };
    }), origin);
    expect(feed).toEqual({ title: "Wesley's Blog", home: origin + "/", self: origin + "/rss.xml", items });
  });
}
