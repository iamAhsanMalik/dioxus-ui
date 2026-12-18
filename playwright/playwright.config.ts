import { defineConfig, devices } from "@playwright/test";
const path = require("path");

const staticDir = process.env.PLAYWRIGHT_STATIC_DIR;

/**
 * See https://playwright.dev/docs/test-configuration.
 */
export default defineConfig({
  testDir: ".",
  /* Run tests in files in parallel */
  fullyParallel: true,
  /* Fail the build on CI if you accidentally left test.only in the source code. */
  forbidOnly: !!process.env.CI,
  /* Retry on CI only */
  retries: process.env.CI ? 2 : 0,
  /* Use 2 workers per shard on CI (static bundle server has negligible CPU overhead) */
  workers: process.env.CI ? 2 : undefined,
  /* Reporter to use. See https://playwright.dev/docs/test-reporters */
  reporter: process.env.CI ? [["list"], ["html"]] : "html",
  /* Shared settings for all the projects below. See https://playwright.dev/docs/api/class-testoptions. */
  use: {
    /* Collect trace when retrying the failed test. See https://playwright.dev/docs/trace-viewer */
    trace: "on-first-retry",
  },

  // Fail fast on hangs instead of stalling a shard for 5 minutes.
  timeout: 60 * 1000,

  /* Configure projects for major browsers */
  projects: [
    {
      name: "chromium",
      grepInvert: /mobile/,
      use: { ...devices["Desktop Chrome"] },
    },

    {
      name: "firefox",
      grepInvert: /mobile/,
      use: { ...devices["Desktop Firefox"] },
    },

    {
      name: "webkit",
      grepInvert: /mobile/,
      use: { ...devices["Desktop Safari"] },
      // Webkit is slower, so we give it more time.
      expect: {
        timeout: 30 * 1000, // 30 seconds
      },
    },

    // Temporarily disabled mobile tests in CI. The mobile browser CI downloads acts different than the local tests which pass
    // /* Test against mobile viewports. */
    // {
    //   name: "Mobile Chrome",
    //   grep: /mobile/,
    //   use: { ...devices["Pixel 5"] },
    // },

    // {
    //   name: "Mobile Safari",
    //   grep: /mobile/,
    //   use: { ...devices["iPhone 12"] },
    // },
  ],

  /* Serve prebuilt static bundle on CI, or run dx dev server locally */
  webServer: staticDir
    ? {
        cwd: __dirname,
        command: "node serve-static.mjs",
        port: 8080,
        timeout: 30 * 1000,
        reuseExistingServer: !process.env.CI,
        stdout: "pipe",
      }
    : {
        cwd: path.join(process.cwd(), "../preview"),
        command: "dx run --web --release",
        port: 8080,
        timeout: 50 * 60 * 1000,
        reuseExistingServer: !process.env.CI,
        stdout: "pipe",
      },
});
