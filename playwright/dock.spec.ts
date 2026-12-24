import { test, expect } from "@playwright/test";

test("Dock switches tabs, zooms panes, and closes tabs", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=dock&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });
  const frame = page.locator("#component-preview-frame").first();

  await expect(frame.locator('[data-dock-panel="files"]')).toBeVisible();
  await expect(async () => {
    await frame.getByRole("tab", { name: "Outline" }).click();
    await expect(frame.locator('[data-dock-panel="outline"]')).toBeVisible({ timeout: 1500 });
  }).toPass({ timeout: 15000 });

  await frame.getByRole("button", { name: "Zoom editor pane" }).click();
  await expect(frame.locator('[data-dock-pane="editor"]')).toHaveAttribute("data-zoomed", "true");
  await expect(frame.locator('[data-dock-pane="explorer"]')).toBeHidden();

  await frame.getByRole("button", { name: "Zoom editor pane" }).click();
  await expect(frame.locator('[data-dock-pane="explorer"]')).toBeVisible();

  await frame.getByRole("button", { name: "Close notes tab" }).click();
  await expect(frame.getByRole("tab", { name: "notes.md" })).toHaveCount(0);
});

test("Dock supports WAI-ARIA keyboard navigation across tabs", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=dock&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });
  const frame = page.locator("#component-preview-frame").first();

  const filesTab = frame.getByRole("tab", { name: "Files" });
  const outlineTab = frame.getByRole("tab", { name: "Outline" });

  await expect(filesTab).toHaveAttribute("aria-selected", "true");
  await expect(filesTab).toHaveAttribute("tabindex", "0");
  await expect(outlineTab).toHaveAttribute("tabindex", "-1");

  await filesTab.focus();
  await page.keyboard.press("ArrowRight");
  await expect(outlineTab).toBeFocused();
  await expect(outlineTab).toHaveAttribute("aria-selected", "true");
  await expect(frame.locator('[data-dock-panel="outline"]')).toBeVisible();

  await page.keyboard.press("ArrowLeft");
  await expect(filesTab).toBeFocused();
  await expect(filesTab).toHaveAttribute("aria-selected", "true");

  await page.keyboard.press("End");
  await expect(outlineTab).toBeFocused();

  await page.keyboard.press("Home");
  await expect(filesTab).toBeFocused();
});
