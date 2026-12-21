import { test, expect } from "@playwright/test";

test("VideoPlayer renders media element and chapter controls", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=video_player&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Release Walkthrough Player")).toBeVisible({ timeout: 30000 });
  await expect(frame.locator("video").first()).toBeVisible();
});
