import { test, expect } from "@playwright/test";

test("Label focuses its associated input on click", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=label&");
  const frame = page.locator("#component-preview-frame").first();
  const label = frame.locator('label[for="name"]');
  const input = frame.locator("#name");

  await expect(label).toBeVisible({ timeout: 30000 });
  await label.click();
  await expect(input).toBeFocused();

  await input.fill("Ahsan");
  await expect(input).toHaveValue("Ahsan");
});
