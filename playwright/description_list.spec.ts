import { test, expect } from "@playwright/test";

test("DescriptionList renders structured dt/dd key-value pairs", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=description_list&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  const list = frame.locator("[data-dl-root]");
  await expect(list).toBeVisible();
  await expect(list.locator("dt")).toHaveCount(4);
  await expect(list.locator("dd").first()).toHaveText("Dioxus 0.8");
});
