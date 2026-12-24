import { test, expect } from "@playwright/test";

test("GridLayout moves and resizes widgets via controls and keyboard", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=grid_layout&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const traffic = frame.locator('[data-grid-item="traffic"]');
  await expect(traffic).toHaveAttribute("data-col-span", "3");

  await frame.getByRole("button", { name: "Resize Traffic widget" }).click();
  await expect(traffic).toHaveAttribute("data-col-span", "4");

  const handle = frame.getByRole("button", { name: "Move Traffic widget" });
  await handle.focus();
  await handle.press("ArrowRight");
  await expect(traffic).toHaveAttribute("data-col", "2");
});
