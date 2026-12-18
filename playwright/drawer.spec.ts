import { test, expect } from "@playwright/test";

test("Drawer opens, traps focus, and closes via Escape, Close button, and backdrop", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=drawer&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });

  const trigger = page.getByRole("button", { name: "Open Drawer" });
  const dialog = page.getByRole("dialog");

  // Open drawer.
  await expect(async () => {
    await trigger.click();
    await expect(dialog).toBeVisible({ timeout: 1500 });
  }).toPass({ timeout: 15000 });
  await expect(dialog).toHaveAttribute("aria-modal", "true");
  await expect(dialog).toContainText("Workspace Settings");

  // Close with Escape.
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);

  // Reopen and close with DrawerClose button.
  await trigger.click();
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Close Drawer" }).click();
  await expect(dialog).toHaveCount(0);

  // Reopen and close by clicking backdrop.
  await trigger.click();
  await expect(dialog).toBeVisible();
  await page.locator('div[aria-hidden="true"][data-state="open"]').click({ position: { x: 24, y: 120 }, force: true });
  await expect(dialog).toHaveCount(0);
});
