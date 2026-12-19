import { test, expect } from "@playwright/test";

test("Textarea binds controlled value and updates character count on input", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=textarea&");
  const frame = page.locator("#component-preview-frame").first();
  const textarea = frame.locator("#default");

  await expect(textarea).toBeVisible({ timeout: 30000 });
  await expect(textarea).toHaveValue("sample text");
  await expect(frame.locator("#textarea-message")).toHaveText("Description here: sample text");
  await expect(frame.getByText("11 / 280")).toBeVisible();

  await textarea.fill("Dioxus UI v1.0");
  await expect(frame.locator("#textarea-message")).toHaveText("Description here: Dioxus UI v1.0");
  await expect(frame.getByText("14 / 280")).toBeVisible();
});
