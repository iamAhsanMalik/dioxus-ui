import { test, expect } from "@playwright/test";

test("Rating updates value via click and keyboard arrow keys", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=rating&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const group = frame.getByRole("radiogroup");
  await expect(group).toBeVisible();

  const items = group.getByRole("radio");
  await expect(items).toHaveCount(5);
  await expect(items.nth(2)).toHaveAttribute("aria-checked", "true");

  // Click 5th star.
  await items.nth(4).click();
  await expect(items.nth(4)).toHaveAttribute("aria-checked", "true");
  await expect(page.locator("[data-rating-demo-value]")).toContainText("5");

  // Keyboard ArrowLeft decrements rating.
  await items.nth(4).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(page.locator("[data-rating-demo-value]")).toContainText("4");
});
