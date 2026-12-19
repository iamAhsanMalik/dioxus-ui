import { test, expect } from "@playwright/test";

test("Card renders all compound slots and submits embedded form", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=card&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.locator('[data-slot="card"]')).toBeVisible({ timeout: 30000 });

  for (const slot of [
    "card-header",
    "card-title",
    "card-description",
    "card-action",
    "card-content",
    "card-footer",
  ]) {
    await expect(frame.locator(`[data-slot="${slot}"]`)).toBeVisible();
  }

  await expect(frame.locator('h3[data-slot="card-title"]')).toBeVisible();
  await expect(frame.locator('p[data-slot="card-description"]')).toBeVisible();

  await frame.locator("#email").fill("alice@dioxus.dev");
  await frame.getByRole("button", { name: "Login", exact: true }).click();
  await expect(frame.getByText("Signed in as alice@dioxus.dev")).toBeVisible();
});
