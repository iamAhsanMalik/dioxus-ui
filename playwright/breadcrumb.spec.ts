import { test, expect } from "@playwright/test";

test("Breadcrumb renders navigation landmark and current page", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=breadcrumb&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const nav = frame.getByRole("navigation", { name: "Breadcrumb" });
  await expect(nav).toBeVisible();
  await expect(nav.locator('[aria-current="page"]')).toHaveText("Breadcrumb");
});
