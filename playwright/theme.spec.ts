import { test, expect } from "@playwright/test";

test("ThemeProvider toggles theme mode and updates data-theme attribute", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=theme&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const frame = page.locator("#component-preview-frame").first();
  const provider = frame.locator("[data-theme][data-theme-mode]").first();
  const toggle = frame.locator("[data-theme-toggle]");

  await expect(provider).toHaveAttribute("data-theme", "light");
  await expect(async () => {
    await toggle.click();
    await expect(provider).toHaveAttribute("data-theme", "dark", { timeout: 1500 });
  }).toPass({ timeout: 15000 });
});
