import { defineConfig, devices } from "@playwright/test";

const baseOrigin = process.env.HIOH_BASE_URL ?? "http://127.0.0.1:4173";
const basePath = process.env.HIOH_BASE_PATH ?? "/";
const baseURL = new URL(basePath, `${baseOrigin}/`).toString();
const webServer = process.env.HIOH_BASE_URL
  ? undefined
  : {
      command: "pnpm preview --host 127.0.0.1",
      url: baseURL,
      reuseExistingServer: !process.env.CI,
      timeout: 120_000,
    };

export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
  workers: process.env.CI ? 1 : undefined,
  reporter: "list",
  use: {
    baseURL,
    trace: "on-first-retry",
    ...devices["Desktop Chrome"],
  },
  webServer,
});
