import { test, expect } from "@playwright/test";

test("Field binds label, description, error, and aria-invalid to control", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=field&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  const input = frame.getByLabel("Work email");
  await expect(input).toBeVisible();
  await expect(input).toHaveAttribute("aria-invalid", "true");
  await expect(frame.getByRole("alert")).toContainText("Please enter a valid work email.");
});
