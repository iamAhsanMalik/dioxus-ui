import { test, expect } from "@playwright/test";

test("Command filters items, navigates with arrows, and selects on Enter", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=command&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const frame = page.locator("#component-preview-frame");
  const input = frame.locator('[data-command-input="true"]');
  await expect(input).toBeVisible();

  const options = frame.getByRole("option");
  await expect(options).toHaveCount(5);

  // Navigate with ArrowDown and select via Enter.
  await expect(async () => {
    await input.click();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(page.locator("[data-command-selected]")).toContainText("search", { timeout: 1500 });
  }).toPass({ timeout: 15000 });

  // Search filtering narrows matching options.
  await input.fill("bill");
  await expect(options).toHaveCount(1);
  await expect(options.first()).toContainText("Billing");
  await page.keyboard.press("Enter");
  await expect(page.locator("[data-command-selected]")).toContainText("billing");

  // Unmatched query displays empty state.
  await input.fill("zzzz-no-match");
  await expect(options).toHaveCount(0);
  await expect(page.locator("[data-command-empty]")).toBeVisible();
});
