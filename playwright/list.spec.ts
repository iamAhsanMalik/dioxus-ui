import { test, expect } from "@playwright/test";

test("List filters sectioned items and updates selection", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=list&", {
    timeout: 20 * 60 * 1000,
  });

  await expect(page.locator("[data-list-item]")).toHaveCount(3);

  const search = page.getByRole("searchbox", { name: "Filter list" });
  await search.fill("manifest");
  await expect(page.locator("[data-list-item]")).toHaveCount(1);
  await expect(page.locator('[data-list-item="Cargo.toml"]')).toBeVisible();

  await page.locator('[data-list-item="Cargo.toml"]').click();
  await expect(page.locator("[data-list-selected]")).toHaveAttribute("data-list-selected", "Cargo.toml");
});
