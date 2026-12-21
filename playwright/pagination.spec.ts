import { test, expect } from "@playwright/test";

test("Pagination renders navigation landmark and active page state", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=pagination&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const nav = frame.getByRole("navigation", { name: "pagination" });
  await expect(nav).toBeVisible();
  await expect(nav.locator('[aria-current="page"]')).toHaveText("2");
  await expect(nav.getByRole("link", { name: /Previous/i })).toBeVisible();
  await expect(nav.getByRole("link", { name: /Next/i })).toBeVisible();
});
