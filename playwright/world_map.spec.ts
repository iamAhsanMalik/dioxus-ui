import { test, expect } from "@playwright/test";

test.describe("WorldMap", () => {
  test("renders SVG/Canvas shipment route map, switches hub via Select, and shows country labels on zoom", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=world_map&", {
      timeout: 20 * 60 * 1000,
      waitUntil: "networkidle",
    });

    const frame = page.locator("#component-preview-frame").first();
    const svgMap = frame.locator('svg[data-world-map-canvas][data-renderer="svg"]').first();
    await expect(svgMap).toBeVisible({ timeout: 30000 });
    await expect(svgMap).toHaveAttribute("data-projection", "flat");

    const distBadge = frame.locator("[data-shipment-distance]").first();
    await expect(distBadge).toBeVisible();
    const initialDist = await distBadge.getAttribute("data-shipment-distance");
    expect(Number(initialDist)).toBeGreaterThan(9000);

    // Switch destination hub to Singapore (SG) via dioxus-ui Select -> short lane from Port Klang (~320 km)
    const destTrigger = frame.locator("#wm-dest button").first();
    await expect(async () => {
      await destTrigger.click();
      const sgOpt = page.getByRole("option", { name: "Singapore (SG)" }).first();
      await expect(sgOpt).toBeVisible({ timeout: 1500 });
      await sgOpt.click();
      const km = Number(await distBadge.getAttribute("data-shipment-distance"));
      expect(km).toBeLessThan(600);
    }).toPass({ timeout: 15000 });

    // Zoom in -> real Natural Earth country labels appear
    await frame.getByRole("button", { name: "Zoom in" }).click();
    await expect(frame.locator("[data-world-map-labels] text").first()).toBeVisible();

    // Switch to Globe projection
    await frame.getByRole("button", { name: "Globe" }).click();
    await expect(svgMap).toHaveAttribute("data-projection", "globe");

    // Switch to HTML5 Canvas renderer
    await frame.getByRole("button", { name: "Canvas" }).click();
    const canvasMap = frame
      .locator('canvas[data-world-map-canvas][data-renderer="canvas"]')
      .first();
    await expect(canvasMap).toBeVisible();
    await expect(canvasMap).toHaveAttribute("data-projection", "globe");
  });
});
