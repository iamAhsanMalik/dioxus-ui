import { test, expect } from "@playwright/test";

test("Alert renders semantic status and alert ARIA roles", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=alert&", {
    timeout: 20 * 60 * 1000,
  });

  await expect(page.getByRole("status").filter({ hasText: "System update" })).toBeVisible();
  await expect(page.getByRole("alert").filter({ hasText: "Action required" })).toBeVisible();
});
