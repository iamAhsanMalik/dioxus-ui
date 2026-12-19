import { test, expect } from "@playwright/test";

test("Form validates email input, submits valid data, and resets state", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=form&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Create workspace")).toBeVisible({ timeout: 30000 });

  // Invalid submission triggers FormMessage alert
  await frame.locator("#form-email").fill("not-an-email");
  await frame.getByRole("button", { name: "Create", exact: true }).click();
  await expect(frame.getByRole("alert")).toContainText(
    "Enter a valid email address before submitting."
  );

  // Valid submission clears error and shows confirmation
  await frame.locator("#form-email").fill("dev@dioxus.dev");
  await frame.locator("#form-workspace").fill("acme-studio");
  await frame.getByRole("button", { name: "Create", exact: true }).click();
  await expect(frame.getByText("Workspace created for dev@dioxus.dev!")).toBeVisible();

  // Reset clears fields and status
  await frame.getByRole("button", { name: "Reset", exact: true }).click();
  await expect(frame.locator("#form-email")).toHaveValue("");
  await expect(frame.getByText("Workspace created for dev@dioxus.dev!")).toHaveCount(0);
});
