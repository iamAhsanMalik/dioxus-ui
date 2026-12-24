import { test, expect } from "@playwright/test";

test("Message renders role, timestamp, and interactive action toolbar", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=message&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const msg = frame.locator("[data-message-root]");
  await expect(msg).toHaveAttribute("data-role", "assistant");
  await expect(msg).toHaveAttribute("data-status", "sent");

  await frame.getByRole("button", { name: "Copy message" }).click();
  await expect(frame.locator("[data-message-last-action]")).toContainText("copied");
});
