import { test, expect } from "@playwright/test";

test("Kbd renders semantic keyboard elements", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=kbd&", {
    timeout: 20 * 60 * 1000,
  });

  const keys = page.locator("[data-kbd-group] > kbd");
  await expect(keys).toHaveCount(3);
  await expect(keys.nth(0)).toHaveText("Ctrl");
  await expect(keys.nth(2)).toHaveText("P");
});
