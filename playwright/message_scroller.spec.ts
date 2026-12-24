import { test, expect } from "@playwright/test";

test("MessageScroller renders log viewport, appends messages, and clears unread on jump", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=message_scroller&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const viewport = frame.getByRole("log");
  await expect(viewport).toBeVisible();

  const jumpBtn = frame.locator("[data-message-scroller-jump]");
  await expect(jumpBtn).toContainText("2 new messages");
  await jumpBtn.click();
  await expect(jumpBtn).toHaveCount(0);

  await frame.getByRole("button", { name: "Add Message", exact: true }).click();
  await expect(viewport).toContainText("Message #13: New reply");
});
