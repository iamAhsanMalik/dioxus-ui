import { test, expect } from "@playwright/test";

test("DatePicker opens calendar popover and selects a date", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=date_picker&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const trigger = page.getByRole("button", { name: "Show Calendar" }).first();
  await expect(trigger).toBeVisible();
  const dayBtn = page.locator('table tbody td button[data-month="current"]:not([disabled])').first();
  await expect(async () => {
    await trigger.click();
    await expect(dayBtn).toBeVisible({ timeout: 1500 });
  }).toPass({ timeout: 15000 });
  await dayBtn.click();
  // Selecting a date closes the popover.
  await expect(dayBtn).toHaveCount(0);

  // Reopen and verify the selected day state is persisted.
  await trigger.click();
  await expect(
    page.locator('table tbody td button[data-selected="true"]').first()
  ).toBeVisible();
});
