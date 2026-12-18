import { test, expect } from "@playwright/test";

test("Diff renders stats and toggles between Unified and Split modes", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=diff&", {
    timeout: 20 * 60 * 1000,
  });

  const root = page.locator("[data-diff-root]");
  await expect(root).toHaveAttribute("data-mode", "unified");
  await expect(page.locator("[data-diff-stats]")).toContainText("+2");
  await expect(page.locator("[data-diff-stats]")).toContainText("-2");

  const toggle = page.locator("[data-diff-mode-toggle]");
  await toggle.click();
  await expect(root).toHaveAttribute("data-mode", "split");
  await expect(page.locator("[data-diff-split-row]").first()).toBeVisible();
});
