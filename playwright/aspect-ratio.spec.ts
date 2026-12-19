import { test, expect } from "@playwright/test";

test("AspectRatio locks container dimensions across ratio presets", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=aspect_ratio&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Media Frame")).toBeVisible({ timeout: 30000 });

  const container = frame.locator("[style*='padding-bottom']").first();
  await expect(container).toBeVisible();

  // Default 4:3
  await expect(frame.locator("span", { hasText: "4:3" })).toBeVisible();

  // Switch to 16:9
  await frame.getByRole("button", { name: "16:9", exact: true }).click();
  await expect(frame.locator("span", { hasText: "16:9" })).toBeVisible();
  const box169 = await container.boundingBox();
  expect(box169).not.toBeNull();
  expect(Math.abs(box169!.width / box169!.height - 16 / 9)).toBeLessThan(0.15);

  // Switch to 1:1
  await frame.getByRole("button", { name: "1:1", exact: true }).click();
  await expect(frame.locator("span", { hasText: "1:1" })).toBeVisible();
  const box11 = await container.boundingBox();
  expect(box11).not.toBeNull();
  expect(Math.abs(box11!.width / box11!.height - 1)).toBeLessThan(0.15);
});
