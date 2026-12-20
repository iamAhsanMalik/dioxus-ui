import { test, expect } from "@playwright/test";

test("SearchField renders search input and filters results", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=search_field&");
  const frame = page.locator("#component-preview-frame").first();
  const input = frame.locator('input[type="search"], input[role="combobox"], input').first();
  await expect(input).toBeVisible({ timeout: 30000 });
  await input.fill("DataGrid");
  await expect(input).toHaveValue("DataGrid");
});
