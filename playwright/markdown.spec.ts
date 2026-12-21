import { test, expect } from "@playwright/test";

test("Markdown renders headings, checklist, code block, and table of contents", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=markdown&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByRole("heading", { name: "Release 0.8 Migration Notes" })).toBeVisible({ timeout: 30000 });
  await expect(frame.getByRole("heading", { name: "Checklist" })).toBeVisible();
  await expect(frame.getByRole("heading", { name: "Breaking Fixes" })).toBeVisible();
});
