import { test, expect } from "@playwright/test";

test("NumberField supports +/- steppers, min/max clamping, and arrow keys", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=number_field&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const input = frame.getByRole("spinbutton", { name: "Quantity" });
  const inc = frame.getByRole("button", { name: "Increase" });
  const dec = frame.getByRole("button", { name: "Decrease" });

  await expect(input).toHaveValue("5");

  // Stepper buttons.
  await inc.click();
  await expect(input).toHaveValue("6");
  await dec.click();
  await dec.click();
  await expect(input).toHaveValue("4");

  // Keyboard ArrowUp / ArrowDown / Home / End clamping.
  await input.focus();
  await page.keyboard.press("ArrowUp");
  await expect(input).toHaveValue("5");
  await page.keyboard.press("End");
  await expect(input).toHaveValue("10");
  await page.keyboard.press("ArrowUp");
  await expect(input).toHaveValue("10");
  await page.keyboard.press("Home");
  await expect(input).toHaveValue("0");
  await page.keyboard.press("ArrowDown");
  await expect(input).toHaveValue("0");
});
