import { test, expect } from "@playwright/test";

test("Questionnaire navigates multi-step single and multi-select choices and submits", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=questionnaire&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  await expect(frame.locator("[data-questionnaire-progress]")).toHaveText("Step 1 of 2");
  const webOpt = frame.getByRole("radio", { name: "Web (WASM)" });
  await webOpt.click();
  await expect(webOpt).toHaveAttribute("aria-checked", "true");

  await frame.getByRole("button", { name: "Continue" }).click();
  await expect(frame.locator("[data-questionnaire-progress]")).toHaveText("Step 2 of 2");

  const authOpt = frame.getByRole("checkbox", { name: "Authentication" });
  const chartsOpt = frame.getByRole("checkbox", { name: "Charts" });
  await authOpt.click();
  await chartsOpt.click();
  await expect(authOpt).toHaveAttribute("aria-checked", "true");
  await expect(chartsOpt).toHaveAttribute("aria-checked", "true");

  await frame.getByRole("button", { name: "Finish" }).click();
  await expect(frame.locator("[data-questionnaire-submitted]")).toContainText("features=auth,charts;target=web");
});

test("Questionnaire supports WAI-ARIA radiogroup keyboard navigation", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=questionnaire&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const webOpt = frame.getByRole("radio", { name: "Web (WASM)" });
  const desktopOpt = frame.getByRole("radio", { name: "Desktop" });

  await webOpt.focus();
  await page.keyboard.press("ArrowDown");
  await expect(desktopOpt).toBeFocused();
  await expect(desktopOpt).toHaveAttribute("aria-checked", "true");

  await page.keyboard.press("ArrowUp");
  await expect(webOpt).toBeFocused();
  await expect(webOpt).toHaveAttribute("aria-checked", "true");
});
