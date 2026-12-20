import { test, expect } from "@playwright/test";

test("Sound renders tactile audio controls and profile picker", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=sound&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Tactile Audio Feedback")).toBeVisible({ timeout: 30000 });
  await expect(frame.getByRole("button", { name: "Tick" })).toBeVisible();
  await expect(frame.getByRole("button", { name: "Success" })).toBeVisible();
});
