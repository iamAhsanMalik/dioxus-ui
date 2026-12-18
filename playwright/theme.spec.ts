import { test, expect } from "@playwright/test";

test("ThemeProvider toggles theme mode and updates data-theme attribute", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=theme&", {
    timeout: 20 * 60 * 1000,
  });

  const provider = page.locator("[data-theme-mode]");
  const toggle = page.locator("[data-theme-toggle]");

  await expect(provider).toHaveAttribute("data-theme", "light");
  await toggle.click();
  await expect(provider).toHaveAttribute("data-theme", "dark");
});
