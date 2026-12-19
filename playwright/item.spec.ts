import { test, expect } from "@playwright/test";

test("Item renders composable rows and handles action clicks", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=item&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Two-factor authentication")).toBeVisible({ timeout: 30000 });

  await frame.getByRole("button", { name: "Configure", exact: true }).click();
  await expect(frame.getByText("Opened 2FA configuration")).toBeVisible();

  await frame.getByRole("link", { name: /Your profile has been verified/ }).click();
  await expect(frame.getByText("Opened verified profile details")).toBeVisible();
});
