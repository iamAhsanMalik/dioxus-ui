import { test, expect } from "@playwright/test";

test("Spinner renders accessible role=status indicators", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=spinner&", {
    timeout: 20 * 60 * 1000,
  });

  const spinner = page.getByRole("status", { name: "Syncing workspace" });
  await expect(spinner).toBeVisible();
});
