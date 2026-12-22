import { test, expect } from "@playwright/test";

test("OtpInput supports digit entry, Backspace, and multi-digit paste", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=otp_input&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const root = frame.locator("[data-otp-root]");
  const input = root.locator('input[autocomplete="one-time-code"]');
  const slots = root.locator("[data-otp-slot]");

  await expect(slots).toHaveCount(6);

  // Type digits sequentially and verify slots fill and advance.
  await input.focus();
  await page.keyboard.type("123");
  await expect(slots.nth(0)).toHaveText("1");
  await expect(slots.nth(1)).toHaveText("2");
  await expect(slots.nth(2)).toHaveText("3");
  await expect(slots.nth(2)).toHaveAttribute("data-filled", "");

  // Backspace removes the last digit.
  await page.keyboard.press("Backspace");
  await expect(slots.nth(2)).toHaveText("");

  // Multi-digit fill/paste completes all 6 slots and fires on_complete.
  await input.fill("482910");
  await expect(slots.nth(0)).toHaveText("4");
  await expect(slots.nth(5)).toHaveText("0");
  await expect(root).toHaveAttribute("data-complete", "");
  await expect(page.locator("[data-otp-completed]")).toContainText("482910");
});
