import { test, expect } from "@playwright/test";

test("Bubble renders start/end placement, streaming state, and typing indicator", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=bubble&", {
    timeout: 20 * 60 * 1000,
  });

  const bubbles = page.locator("[data-bubble-root]");
  await expect(bubbles).toHaveCount(2);
  await expect(bubbles.nth(0)).toHaveAttribute("data-placement", "end");
  await expect(bubbles.nth(1)).toHaveAttribute("data-placement", "start");
  await expect(bubbles.nth(1)).toHaveAttribute("aria-busy", "true");
  await expect(page.getByRole("status", { name: "Assistant is typing" })).toBeVisible();
});
