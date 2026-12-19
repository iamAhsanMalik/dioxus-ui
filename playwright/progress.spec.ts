import { test, expect } from "@playwright/test";

test("Progress exposes progressbar ARIA attributes and responds to pause/reset", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=progress&");
  const frame = page.locator("#component-preview-frame").first();
  const bar = frame.getByRole("progressbar", { name: "Progressbar Demo" });

  await expect(bar).toBeVisible({ timeout: 30000 });
  await expect(bar).toHaveAttribute("aria-valuemin", "0");
  await expect(bar).toHaveAttribute("aria-valuemax", "100");

  await frame.getByRole("button", { name: "Pause", exact: true }).click();
  await expect(frame.getByText("Paused", { exact: true })).toBeVisible();
  await expect(frame.getByRole("button", { name: "Resume", exact: true })).toBeVisible();

  await frame.getByRole("button", { name: "Reset", exact: true }).click();
  await expect(bar).toHaveAttribute("aria-valuenow", "0");
  await expect(frame.getByText("0%", { exact: true })).toBeVisible();
});
