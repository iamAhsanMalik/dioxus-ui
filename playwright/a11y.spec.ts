import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

const BASE_URL = "http://127.0.0.1:8080";

const AXE_COMPONENT_SAMPLES = [
  "accordion",
  "alert",
  "alert_dialog",
  "breadcrumb",
  "button",
  "checkbox",
  "collapsible",
  "color_picker",
  "combobox",
  "command",
  "date_picker",
  "dialog",
  "drawer",
  "field",
  "fieldset",
  "input",
  "menubar",
  "meter",
  "number_field",
  "pagination",
  "popover",
  "progress",
  "radio_group",
  "rating",
  "resizable",
  "select",
  "sheet",
  "skeleton",
  "slider",
  "spinner",
  "stepper",
  "switch",
  "tabs",
  "textarea",
  "toast",
  "toggle",
  "toggle_group",
  "toolbar",
  "tooltip",
  "tree_view",
];

test.describe("automated WCAG 2.2 AA axe scans across component demos", () => {
  for (const name of AXE_COMPONENT_SAMPLES) {
    test(`${name}: passes axe-core WCAG 2.2 AA rules`, async ({ page }) => {
      await page.goto(`${BASE_URL}/component/?name=${name}&`);
      const stage = page.locator(".dx-component-preview-frame").first();
      await stage.waitFor({ state: "visible" });

      const results = await new AxeBuilder({ page })
        .include(".dx-component-preview-frame")
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .disableRules(["color-contrast"])
        .analyze();

      expect(results.violations).toEqual([]);
    });
  }
});

test.describe("practical WAI-ARIA & keyboard accessibility contracts", () => {
  test("Accordion: panels expose role=region + aria-labelledby and support Arrow/Home/End keys", async ({
    page,
  }) => {
    await page.goto(`${BASE_URL}/component/?name=accordion&`);
    const stage = page.locator(".dx-component-preview-frame").first();
    await stage.waitFor({ state: "visible" });

    const triggers = stage.locator("button[aria-expanded]");
    const count = await triggers.count();
    expect(count).toBeGreaterThanOrEqual(2);

    const firstTrigger = triggers.first();
    await firstTrigger.focus();
    await firstTrigger.click();
    await expect(firstTrigger).toHaveAttribute("aria-expanded", "true");

    const triggerId = await firstTrigger.getAttribute("id");
    expect(triggerId).toBeTruthy();

    const controlledId = await firstTrigger.getAttribute("aria-controls");
    expect(controlledId).toBeTruthy();

    const panel = page.locator(`[id="${controlledId}"]`);
    await expect(panel).toHaveAttribute("role", "region");
    await expect(panel).toHaveAttribute("aria-labelledby", triggerId!);

    // Keyboard navigation: End moves to last trigger, Home moves back to first
    await firstTrigger.focus();
    await page.keyboard.press("End");
    await expect(triggers.last()).toBeFocused();
    await page.keyboard.press("Home");
    await expect(firstTrigger).toBeFocused();
  });

  test("Tabs: tablist has aria-orientation and tabpanel references active tab via aria-labelledby", async ({
    page,
  }) => {
    await page.goto(`${BASE_URL}/component/?name=tabs&`);
    const stage = page.locator(".dx-component-preview-frame").first();
    await stage.waitFor({ state: "visible" });

    const tablist = stage.getByRole("tablist").first();
    await expect(tablist).toHaveAttribute("aria-orientation", /^(horizontal|vertical)$/);

    const activeTab = tablist.locator('[role="tab"][aria-selected="true"]').first();
    const tabId = await activeTab.getAttribute("id");
    expect(tabId).toBeTruthy();

    const activePanel = stage.locator('[role="tabpanel"]:not([hidden])').first();
    await expect(activePanel).toHaveAttribute("aria-labelledby", tabId!);
  });

  test("Tooltip: aria-describedby is absent when closed and present when open", async ({
    page,
  }) => {
    await page.goto(`${BASE_URL}/component/?name=tooltip&`);
    const stage = page.locator(".dx-component-preview-frame").first();
    await stage.waitFor({ state: "visible" });

    const trigger = stage.locator('[tabindex="0"]').first();
    await expect(trigger).not.toHaveAttribute("aria-describedby", /.+/);

    await trigger.focus();
    await expect(stage.getByRole("tooltip")).toBeVisible();
    const describedBy = await trigger.getAttribute("aria-describedby");
    expect(describedBy).toBeTruthy();

    await page.keyboard.press("Escape");
    await expect(stage.getByRole("tooltip")).toBeHidden();
    await expect(trigger).not.toHaveAttribute("aria-describedby", /.+/);
  });

  test("Sheet: close button has accessible name and Escape closes the dialog", async ({
    page,
  }) => {
    await page.goto(`${BASE_URL}/component/?name=sheet&`);
    const stage = page.locator(".dx-component-preview-frame").first();
    await stage.waitFor({ state: "visible" });

    const openBtn = stage.locator("button").first();
    await openBtn.click();

    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("button", { name: "Close" })).toBeVisible();

    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
  });

  test("Reduced motion: prefers-reduced-motion disables transition/animation durations", async ({
    page,
  }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto(`${BASE_URL}/component/?name=button&`);
    const stage = page.locator(".dx-component-preview-frame").first();
    await stage.waitFor({ state: "visible" });

    const btn = stage.locator("button").first();
    const duration = await btn.evaluate((el) => getComputedStyle(el).transitionDuration);
    expect(parseFloat(duration)).toBeLessThanOrEqual(0.001);
  });
});
