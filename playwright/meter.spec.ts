import { test, expect } from "@playwright/test";

test("Meter renders role=meter with value bounds", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=meter&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const meter = frame.getByRole("meter");
  await expect(meter).toBeVisible();
  await expect(meter).toHaveAttribute("aria-valuenow", "72");
  await expect(meter).toHaveAttribute("aria-valuemin", "0");
  await expect(meter).toHaveAttribute("aria-valuemax", "100");
});
