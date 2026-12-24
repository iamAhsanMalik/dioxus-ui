import { test, expect } from "@playwright/test";

test("Marker renders citation pills and fires click handler when interactive", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=marker&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const citation = frame.getByRole("button", { name: /dioxus\.dev/i });
  await expect(citation).toBeVisible();
  await citation.click();
  await expect(frame.locator("[data-marker-active]")).toContainText("dioxus.dev");
});
