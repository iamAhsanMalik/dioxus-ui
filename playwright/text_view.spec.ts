import { test, expect } from "@playwright/test";

test("TextView renders parsed Markdown blocks and fires copy callback", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=text_view&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  await expect(frame.locator('[data-text-view-block="h1"]')).toHaveText("Dioxus UI");
  await expect(frame.locator('[data-text-view-block="quote"]')).toContainText("Built for Dioxus 0.8");
  await expect(frame.locator('[data-text-view-block="list"] li')).toHaveCount(2);

  await frame.getByRole("button", { name: "Copy code" }).click();
  await expect(frame.locator("[data-text-view-copied]")).toContainText("let ready = true;");
});
