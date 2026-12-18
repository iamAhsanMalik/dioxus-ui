import { test, expect } from "@playwright/test";

test("Dock switches tabs, zooms panes, and closes tabs", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=dock&", {
    timeout: 20 * 60 * 1000,
  });

  await expect(page.locator('[data-dock-panel="files"]')).toBeVisible();
  await page.getByRole("tab", { name: "Outline" }).click();
  await expect(page.locator('[data-dock-panel="outline"]')).toBeVisible();

  await page.getByRole("button", { name: "Zoom editor pane" }).click();
  await expect(page.locator('[data-dock-pane="editor"]')).toHaveAttribute("data-zoomed", "true");
  await expect(page.locator('[data-dock-pane="explorer"]')).toBeHidden();

  await page.getByRole("button", { name: "Zoom editor pane" }).click();
  await expect(page.locator('[data-dock-pane="explorer"]')).toBeVisible();

  await page.getByRole("button", { name: "Close notes tab" }).click();
  await expect(page.getByRole("tab", { name: "notes.md" })).toHaveCount(0);
});
