import { test, expect } from "@playwright/test";

test("Stepper advances active step and updates aria-current", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=stepper&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const items = frame.locator("[data-stepper-item]");
  await expect(items).toHaveCount(3);
  await expect(items.nth(0)).toHaveAttribute("aria-current", "step");

  // Click step 2 trigger.
  await frame.getByRole("button", { name: /Workspace/i }).click();
  await expect(items.nth(0)).toHaveAttribute("data-state", "completed");
  await expect(items.nth(1)).toHaveAttribute("aria-current", "step");
  await expect(page.locator("[data-stepper-demo-step]")).toContainText("Current step: 2");
});
