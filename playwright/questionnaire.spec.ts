import { test, expect } from "@playwright/test";

test("Questionnaire navigates multi-step single and multi-select choices and submits", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=questionnaire&", {
    timeout: 20 * 60 * 1000,
  });

  await expect(page.locator("[data-questionnaire-progress]")).toHaveText("Step 1 of 2");
  const webOpt = page.getByRole("radio", { name: "Web (WASM)" });
  await webOpt.click();
  await expect(webOpt).toHaveAttribute("aria-checked", "true");

  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.locator("[data-questionnaire-progress]")).toHaveText("Step 2 of 2");

  const authOpt = page.getByRole("checkbox", { name: "Authentication" });
  const chartsOpt = page.getByRole("checkbox", { name: "Charts" });
  await authOpt.click();
  await chartsOpt.click();
  await expect(authOpt).toHaveAttribute("aria-checked", "true");
  await expect(chartsOpt).toHaveAttribute("aria-checked", "true");

  await page.getByRole("button", { name: "Finish" }).click();
  await expect(page.locator("[data-questionnaire-submitted]")).toContainText("features=auth,charts;target=web");
});

test("Questionnaire supports WAI-ARIA radiogroup keyboard navigation", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=questionnaire&", {
    timeout: 20 * 60 * 1000,
  });

  const webOpt = page.getByRole("radio", { name: "Web (WASM)" });
  const desktopOpt = page.getByRole("radio", { name: "Desktop" });

  await webOpt.focus();
  await page.keyboard.press("ArrowDown");
  await expect(desktopOpt).toBeFocused();
  await expect(desktopOpt).toHaveAttribute("aria-checked", "true");

  await page.keyboard.press("ArrowUp");
  await expect(webOpt).toBeFocused();
  await expect(webOpt).toHaveAttribute("aria-checked", "true");
});
