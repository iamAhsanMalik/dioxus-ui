import { test, expect } from "@playwright/test";

test("TimeField updates Hour/Minute via ArrowUp/ArrowDown and toggles AM/PM", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=time_field&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const segments = frame.locator('[data-time-segment][role="spinbutton"]');
  await expect(segments).toHaveCount(2);

  // Increment hour from 09 -> 10.
  await segments.nth(0).focus();
  await page.keyboard.press("ArrowUp");
  await expect(frame.locator("[data-time-demo-value]")).toContainText("10:30");

  // Decrement minute from 30 -> 29.
  await segments.nth(1).focus();
  await page.keyboard.press("ArrowDown");
  await expect(frame.locator("[data-time-demo-value]")).toContainText("10:29");

  // Toggle AM -> PM -> 22:29.
  const period = frame.locator("[data-time-period]");
  await period.click();
  await expect(frame.locator("[data-time-demo-value]")).toContainText("22:29");
});
