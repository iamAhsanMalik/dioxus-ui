import { test, expect } from "@playwright/test";

test("Chart switches kinds, toggles SVG/Canvas renderer, and toggles legend series", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=chart&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const frame = page.locator("#component-preview-frame").first();
  const root = frame.locator("[data-chart]").first();
  const canvas = frame.locator("[data-chart-canvas]").first();
  await expect(canvas).toHaveAttribute("data-renderer", "svg");
  await expect(root).toHaveAttribute("data-kind", "area");

  // Toggle Revenue series via interactive legend
  const revenueLegend = frame.locator('[data-chart-legend-item="Revenue"]').first();
  await expect(async () => {
    await revenueLegend.click();
    await expect(revenueLegend).toHaveAttribute("data-hidden", "true", { timeout: 1500 });
  }).toPass({ timeout: 15000 });
  await revenueLegend.click();
  await expect(revenueLegend).toHaveAttribute("data-hidden", "false");

  // Switch chart kinds: Stacked, Donut, Candlestick
  await frame.getByRole("button", { name: "Stacked" }).click();
  await expect(root).toHaveAttribute("data-kind", "stacked-bar");

  await frame.getByRole("button", { name: "Donut" }).click();
  await expect(root).toHaveAttribute("data-kind", "donut");

  await frame.getByRole("button", { name: "Candlestick" }).click();
  await expect(root).toHaveAttribute("data-kind", "candlestick");

  // Switch renderer to high-speed HTML5 <canvas>
  await frame.getByRole("button", { name: "Canvas" }).click();
  await expect(frame.locator("canvas[data-chart-canvas]").first()).toHaveAttribute(
    "data-renderer",
    "canvas",
  );
});
