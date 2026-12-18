import { test, expect } from "@playwright/test";

test("Chart switches kinds, toggles SVG/Canvas renderer, and toggles legend series", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=chart&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const canvas = page.locator("[data-chart-canvas]");
  await expect(canvas).toHaveAttribute("data-renderer", "svg");
  await expect(canvas).toHaveAttribute("data-kind", "area");

  // Toggle Revenue series via interactive legend
  const revenueLegend = page.locator('[data-chart-legend-item="Revenue"]');
  await expect(async () => {
    await revenueLegend.click();
    await expect(revenueLegend).toHaveAttribute("data-hidden", "true", { timeout: 1500 });
  }).toPass({ timeout: 15000 });
  await revenueLegend.click();
  await expect(revenueLegend).toHaveAttribute("data-hidden", "false");

  // Switch chart kinds: Stacked, Donut, Candlestick
  await page.getByRole("button", { name: "Stacked" }).click();
  await expect(canvas).toHaveAttribute("data-kind", "stacked-bar");

  await page.getByRole("button", { name: "Donut" }).click();
  await expect(canvas).toHaveAttribute("data-kind", "pie");

  await page.getByRole("button", { name: "Candlestick" }).click();
  await expect(canvas).toHaveAttribute("data-kind", "candlestick");

  // Switch renderer to high-speed HTML5 <canvas>
  await page.getByRole("button", { name: "Canvas" }).click();
  await expect(page.locator("canvas[data-chart-canvas]")).toHaveAttribute(
    "data-renderer",
    "canvas",
  );
});
