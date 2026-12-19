import { test, expect } from "@playwright/test";

test("Skeleton renders aria-hidden placeholders and toggles to loaded content", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=skeleton&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Loading Placeholders")).toBeVisible({ timeout: 30000 });

  const skeletons = frame.locator('[aria-hidden="true"]');
  expect(await skeletons.count()).toBeGreaterThanOrEqual(6);

  await frame.getByRole("button", { name: "Preview loaded", exact: true }).click();
  await expect(frame.getByText("Ahsan Malik")).toBeVisible();
  await expect(frame.getByRole("button", { name: "Show skeleton", exact: true })).toBeVisible();

  await frame.getByRole("button", { name: "Show skeleton", exact: true }).click();
  await expect(frame.getByText("Ahsan Malik")).toHaveCount(0);
});
