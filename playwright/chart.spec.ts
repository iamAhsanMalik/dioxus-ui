import { test, expect } from "@playwright/test";

test("Chart switches kinds and updates tooltip on datum click", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=chart&", {
    timeout: 20 * 60 * 1000,
  });

  const svg = page.locator("[data-chart-canvas]");
  await expect(svg).toBeVisible();
  await expect(svg).toHaveAttribute("data-kind", "bar");

  await page.locator('[data-chart-bar="Apr"]').click();
  await expect(page.locator("[data-chart-tooltip]")).toContainText("Apr: 91.0");

  await page.getByRole("button", { name: "Pie" }).click();
  await expect(svg).toHaveAttribute("data-kind", "pie");
  await expect(page.locator("[data-chart-slice]")).toHaveCount(4);
});
