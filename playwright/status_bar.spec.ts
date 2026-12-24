import { test, expect } from "@playwright/test";

test("StatusBar renders start and end aligned status sections", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=status_bar&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const bar = frame.locator("[data-status-bar]");
  await expect(bar).toBeVisible();
  await expect(bar).toContainText("Branch: main");
  await expect(bar).toContainText("UTF-8");
});
