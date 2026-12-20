import { defineConfig, devices } from "@playwright/test";

const baseURL = process.env.MEDPROOF_WEB_ORIGIN ?? "http://localhost:3000";

export default defineConfig({
  testDir: "./tests",
  testMatch: "**/*.spec.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 150_000,
  reporter: "dot",
  outputDir: "./tests/.results",
  use: {
    ...devices["Desktop Chrome"],
    baseURL,
    headless: true,
    screenshot: "off",
    trace: "off",
    video: "off",
  },
});
