import { test, expect } from "@playwright/test";

test.describe("WorldMap", () => {
  test("renders SVG/Canvas shipment route map and recalculates distance on hub change", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=world_map&");
    const frame = page.locator(".dx-component-preview-frame").first();

    const svgMap = frame.locator('svg[data-world-map-canvas][data-renderer="svg"]').first();
    await expect(svgMap).toBeVisible({ timeout: 30000 });
    await expect(svgMap).toHaveAttribute("data-projection", "flat");

    const distBadge = frame.locator("[data-shipment-distance]").first();
    await expect(distBadge).toBeVisible();
    const initialDist = await distBadge.getAttribute("data-shipment-distance");
    expect(Number(initialDist)).toBeGreaterThan(9000);

    // Switch destination hub to Singapore (SG) -> short lane from Port Klang (~320 km)
    await frame.locator("#wm-dest").selectOption("1");
    await expect
      .poll(async () => Number(await distBadge.getAttribute("data-shipment-distance")))
      .toBeLessThan(600);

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
