import { test, expect } from "@playwright/test";

test("ScrollArea renders overflow viewport and supports vertical scrolling", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=scroll_area&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Release History")).toBeVisible({ timeout: 30000 });
  await expect(frame.getByText("16 releases")).toBeVisible();
  await expect(frame.getByText("v0.8.12")).toBeVisible();

  const viewport = frame.locator('[tabindex="0"]').first();
  await expect(viewport).toBeVisible();

  const metrics = await viewport.evaluate((el) => {
    el.scrollTop = 120;
    return {
      scrollHeight: el.scrollHeight,
      clientHeight: el.clientHeight,
      scrollTop: el.scrollTop,
    };
  });
  expect(metrics.scrollHeight).toBeGreaterThan(metrics.clientHeight);
  expect(metrics.scrollTop).toBeGreaterThan(0);
});
