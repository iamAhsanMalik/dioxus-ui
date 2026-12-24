import { test, expect } from "@playwright/test";

test("Image loads graphic and transitions to loaded state", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=image&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  const img = frame.getByRole("img", { name: "Sample graphic" });
  await expect(img).toBeVisible();
  await expect(frame.locator("[data-image-root]")).toHaveAttribute("data-status", "loaded");
});
