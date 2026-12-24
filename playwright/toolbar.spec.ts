import { test, expect } from "@playwright/test";

test("test", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=toolbar&");
  const frame = page.locator("#component-preview-frame").first();
  let bold = frame.getByRole("button", { name: "Bold" });
  let italic = frame.getByRole("button", { name: "Italic" });
  let underline = frame.getByRole("button", { name: "Underline" });
  let alignLeft = frame.getByRole("button", { name: "Align Left" });
  let alignCenter = frame.getByRole("button", { name: "Align Center" });
  let alignRight = frame.getByRole("button", { name: "Align Right" });
  await frame.focus();
  // Tabbing to the first button should focus it
  await page.keyboard.press("Tab");
  await expect(bold).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(italic).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(underline).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(alignLeft).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(alignCenter).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(alignRight).toBeFocused();
});
