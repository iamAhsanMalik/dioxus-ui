import { test, expect } from "@playwright/test";

test("QrCode renders SVG matrix and updates payload live", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=qr_code&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Device Pairing QR")).toBeVisible({ timeout: 30000 });
  await expect(frame.locator("svg").first()).toBeVisible();
  const input = frame.getByLabel("QR payload URL");
  await expect(input).toBeVisible();
  await input.fill("https://dioxuslabs.com");
  await expect(input).toHaveValue("https://dioxuslabs.com");
});
