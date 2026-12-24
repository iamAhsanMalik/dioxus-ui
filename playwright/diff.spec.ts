import { test, expect } from "@playwright/test";

test("Diff renders stats and toggles between Unified and Split modes", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=diff&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  const root = frame.locator("[data-diff-root]");
  await expect(root).toHaveAttribute("data-mode", "unified");
  await expect(frame.locator("[data-diff-stats]")).toContainText("+2");
  await expect(frame.locator("[data-diff-stats]")).toContainText("-2");

  const toggle = frame.locator("[data-diff-mode-toggle]");
  await toggle.click();
  await expect(root).toHaveAttribute("data-mode", "split");
  await expect(frame.locator("[data-diff-split-row]").first()).toBeVisible();
});
