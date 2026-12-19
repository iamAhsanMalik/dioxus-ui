import { test, expect } from "@playwright/test";

test("Separator renders horizontal and vertical decorative dividers", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=separator&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Dioxus Ui Primitives")).toBeVisible({ timeout: 30000 });

  await expect(frame.locator('[data-orientation="horizontal"]')).toHaveCount(1);
  await expect(frame.locator('[data-orientation="vertical"]')).toHaveCount(3);
  await expect(frame.locator('[role="none"]')).toHaveCount(4);
});
