const { defineConfig } = require("@playwright/test");
const path = require("node:path");

const baseURL = "http://127.0.0.1:18765";
const feedServer = "http://127.0.0.1:18766";
const testFiling = "测试ICP备00000000号-1";

function server(address, env = {}) {
  return {
    command: "./crates/web-server/bin",
    cwd: path.resolve(__dirname, ".."),
    env: { BLOG_PORT: new URL(address).port, BLOG_ICP_NUMBER: "", ...env },
    url: address + "/healthz",
    reuseExistingServer: false,
    gracefulShutdown: { signal: "SIGTERM", timeout: 3000 },
  };
}

module.exports = defineConfig({
  testDir: __dirname,
  outputDir: process.env.TEST_UNDECLARED_OUTPUTS_DIR || "test-results",
  reporter: "list",
  workers: 1,
  use: { baseURL, trace: "retain-on-failure" },
  metadata: { feedServer, testFiling },
  webServer: [
    server(baseURL),
    server(feedServer, { BLOG_PUBLIC_ORIGIN: "https://notes.example.org/", BLOG_ICP_NUMBER: testFiling }),
  ],
});
