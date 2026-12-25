import { test, expect } from "@playwright/test";

test.describe("WorldMap", () => {
  test("renders shipment route map, switches hub via Select, zooms for labels, and switches to Globe", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=world_map&", {
      timeout: 20 * 60 * 1000,
      waitUntil: "networkidle",
    });

    const frame = page.locator("#component-preview-frame").first();
    const svgMap = frame.locator("svg[data-world-map-canvas]").first();
    await expect(svgMap).toBeVisible({ timeout: 30000 });

    const distBadge = frame.locator("[data-shipment-distance]").first();
    await expect(distBadge).toBeVisible();
    const initialDist = await distBadge.getAttribute("data-shipment-distance");
    expect(Number(initialDist)).toBeGreaterThan(5000);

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

    // Zoom in -> Natural Earth progressive country labels appear
    const zoomIn = frame.locator('[data-map-control="zoom-in"]').first();
    await zoomIn.click();
    await expect(frame.locator("[data-world-map-labels] text").first()).toBeVisible();

    // Switch to 3D Orthographic Globe projection
    await frame.getByRole("button", { name: "Globe", exact: true }).click();
    await expect(frame.locator('[data-map-control="projection"]').first()).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });
});
