import { test, expect } from "@playwright/test";

test("Fieldset renders accessible group with legend", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=fieldset&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  const group = frame.getByRole("group", { name: "Shipping Address" });
  await expect(group).toBeVisible();
});
