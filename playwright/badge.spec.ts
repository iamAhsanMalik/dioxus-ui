import { test, expect } from "@playwright/test";

test("Badge renders all style variants and verified icon badge", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=badge&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Status & Release Badges")).toBeVisible({ timeout: 30000 });

  for (const style of ["primary", "secondary", "destructive", "outline"]) {
    await expect(frame.locator(`[data-style="${style}"]`).first()).toBeVisible();
  }

  await expect(frame.getByText("Primary", { exact: true })).toBeVisible();
  await expect(frame.getByText("Secondary", { exact: true })).toBeVisible();
  await expect(frame.getByText("Destructive", { exact: true })).toBeVisible();
  await expect(frame.getByText("Outline", { exact: true })).toBeVisible();
  await expect(frame.getByText("Verified", { exact: true })).toBeVisible();
});
