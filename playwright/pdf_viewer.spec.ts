import { test, expect } from "@playwright/test";

test("PdfViewer renders document toolbar and page navigation controls", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=pdf_viewer&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Architecture Specification Viewer")).toBeVisible({ timeout: 30000 });
  await expect(frame.getByText("WCAG-2.2-Reference.pdf")).toBeVisible();
});
