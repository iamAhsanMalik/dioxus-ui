import { test, expect } from "@playwright/test";

test("DatePicker opens calendar popover and selects a date", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=date_picker&", {
    timeout: 20 * 60 * 1000,
  });

  const trigger = page.getByRole("button", { name: "Show Calendar" }).first();
  await expect(trigger).toBeVisible();
  await trigger.click();

  // Pick a visible enabled day button in the calendar grid.
  const dayBtn = page.locator("table tbody td button:not([disabled])").first();
  await expect(dayBtn).toBeVisible();
  await dayBtn.click();

  await expect(dayBtn).toHaveAttribute("aria-selected", "true");
});
