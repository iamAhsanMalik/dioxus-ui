import { test, expect } from "@playwright/test";

test("Settings switches sections and filters items via search", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=settings&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  await expect(frame.locator("[data-settings-content]")).toContainText("Appearance");

  await frame.getByRole("button", { name: "Security" }).click();
  await expect(frame.locator("[data-settings-content]")).toContainText("Two-Factor Auth");

  const search = frame.getByRole("searchbox", { name: "Search settings" });
  await search.fill("locale");
  await expect(frame.locator("[data-settings-item]")).toHaveCount(1);
  await expect(frame.locator("[data-settings-item]")).toContainText("Language");
});
