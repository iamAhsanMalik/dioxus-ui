import { test, expect } from "@playwright/test";

test("Carousel cycles slides with Next/Previous buttons and indicator tabs", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=carousel&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame");
  const root = frame.locator('[aria-roledescription="carousel"]');
  await expect(root).toBeVisible();
  await expect(page.locator("[data-carousel-demo-index]")).toContainText("Active slide: 1");

  // Click Next -> slide 2.
  await root.locator("[data-carousel-next]").click();
  await expect(page.locator("[data-carousel-demo-index]")).toContainText("Active slide: 2");

  // Click 3rd indicator dot -> slide 3.
  const tabs = root.getByRole("tab");
  await expect(tabs).toHaveCount(3);
  await tabs.nth(2).click();
  await expect(tabs.nth(2)).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("[data-carousel-demo-index]")).toContainText("Active slide: 3");

  // Loop wrap-around: Next from slide 3 -> slide 1.
  await root.locator("[data-carousel-next]").click();
  await expect(page.locator("[data-carousel-demo-index]")).toContainText("Active slide: 1");
});
