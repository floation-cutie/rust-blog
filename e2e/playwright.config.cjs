const { defineConfig } = require("@playwright/test");
const path = require("node:path");

const port = 18765;
const baseURL = "http://127.0.0.1:" + port;

module.exports = defineConfig({
  testDir: __dirname,
  outputDir: process.env.TEST_UNDECLARED_OUTPUTS_DIR || "test-results",
  reporter: "list",
  workers: 1,
  use: { baseURL, trace: "retain-on-failure" },
  webServer: {
    command: "./crates/web-server/bin",
    cwd: path.resolve(__dirname, ".."),
    env: { BLOG_PORT: String(port) },
    url: baseURL + "/healthz",
    reuseExistingServer: false,
    gracefulShutdown: { signal: "SIGTERM", timeout: 3000 },
  },
});
