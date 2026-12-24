import { test, expect } from "@playwright/test";

test("Editor updates line numbers on edit and toggles code fold markers", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=editor&", {
    timeout: 20 * 60 * 1000,
  });

  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.locator("[data-editor-line-number]")).toHaveCount(3);
  await expect(frame.locator("[data-editor-status]")).toContainText("Ln 3, Col 2");

  const foldBtn = frame.getByRole("button", { name: "Toggle fold line 1" });
  await expect(foldBtn).toHaveAttribute("aria-expanded", "true");
  await foldBtn.click();
  await expect(foldBtn).toHaveAttribute("aria-expanded", "false");
  await expect(frame.locator("[data-editor-status]")).toContainText("1 folded");

  const textarea = frame.getByRole("textbox", { name: "Code input" });
  await textarea.fill("fn a() {\n    1\n}\n// end");
  await expect(frame.locator("[data-editor-line-number]")).toHaveCount(4);
});
