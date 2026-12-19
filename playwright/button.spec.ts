import { test, expect } from "@playwright/test";

test("Button renders variants and dispatches click handlers", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=button&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Button Variants")).toBeVisible({ timeout: 30000 });

  for (const label of ["Primary", "Secondary", "Destructive", "Outline", "Ghost", "Link"]) {
    await frame.getByRole("button", { name: label, exact: true }).click();
    await expect(frame.getByText(`Clicked: ${label}`)).toBeVisible();
  }
});
