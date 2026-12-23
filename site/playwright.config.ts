import { defineConfig } from "@playwright/test";

/** The page under test: the one built into dist/, or the one `SITE` names, as the live one. */
const site = process.env.SITE;
const PORT = 4173;

export default defineConfig({
  testDir: "e2e",
  outputDir: "../.tmp/playwright",
  timeout: 120_000,
  expect: { timeout: 30_000 },
  forbidOnly: Boolean(process.env.CI),
  reporter: process.env.CI ? "github" : "list",
  // Each page keeps several cores busy: side by side they would only wait for each other.
  workers: 1,
  use: { baseURL: site ?? `http://localhost:${PORT}`, channel: "chrome", colorScheme: "dark", viewport: { width: 1280, height: 800 } },
  webServer: site ? undefined : { command: `pnpm exec vite preview --config site/vite.config.ts --outDir ../dist --port ${PORT} --strictPort`, cwd: "..", url: `http://localhost:${PORT}` },
});
