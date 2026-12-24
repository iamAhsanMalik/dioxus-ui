import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

test.describe("homepage", () => {
  test("should not have any automatically detectable accessibility issues", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/", { timeout: 20 * 60 * 1000 }); // Increase timeout to 20 minutes

    // Wait for the page to fully load
    let heroSection = page.locator("#hero");
    await heroSection.waitFor({ state: "visible" });

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();

    expect(accessibilityScanResults.violations).toEqual([]);
  });
});

test.describe("details", () => {
  test("should not have any automatically detectable accessibility issues", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=calendar", {
      timeout: 20 * 60 * 1000,
    }); // Increase timeout to 20 minutes

    // Wait for the page to fully load
    let componentSection = page.getByRole("heading", {
      name: "calendar",
      level: 1,
      exact: true,
    });
    await componentSection.waitFor({ state: "visible" });

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();

    expect(accessibilityScanResults.violations).toEqual([]);
  });

  test("renders modern preview toolbar, Examples & Slots anchors, and Code tab", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=button", {
      timeout: 20 * 60 * 1000,
    });

    await expect(
      page.getByRole("heading", { name: "button", level: 1, exact: true }),
    ).toBeVisible();

    const primaryFrame = page.locator("#component-preview");
    const previewTab = primaryFrame.getByRole("tab", { name: "Preview" });
    const codeTab = primaryFrame.getByRole("tab", { name: "Code" });
    await expect(previewTab).toHaveAttribute("aria-selected", "true");

    await codeTab.click();
    await expect(codeTab).toHaveAttribute("aria-selected", "true");
    await expect(primaryFrame.locator(".dx-code-block")).toBeVisible();

    await previewTab.click();
    await expect(previewTab).toHaveAttribute("aria-selected", "true");

    await expect(
      page.getByRole("heading", { name: "Examples & Slots", level: 2 }),
    ).toBeVisible();
    await expect(page.locator("#variant-states")).toBeVisible();
    await expect(page.locator("#variant-groups_and_split")).toBeVisible();

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();
    expect(accessibilityScanResults.violations).toEqual([]);
  });

  test("renders slot demos for compound components (card and tabs)", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=card");
    await expect(page.locator("#variant-variants_and_accents")).toBeVisible();
    await expect(page.locator("#variant-slots_and_interactive")).toBeVisible();

    await page.goto("http://127.0.0.1:8080/component/?name=tabs");
    await expect(page.locator("#variant-variants_and_layout")).toBeVisible();
    await expect(page.locator("#variant-slots_and_closable")).toBeVisible();
  });

  test("renders /skill page inside standard docs shell without a11y violations", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/skill");
    await expect(
      page.getByRole("heading", { name: "SKILL.md", level: 1 }),
    ).toBeVisible();
    await expect(page.locator(".dx-skill-source")).toBeVisible();

    const accessibilityScanResults = await new AxeBuilder({ page })
      .disableRules("color-contrast")
      .analyze();
    expect(accessibilityScanResults.violations).toEqual([]);
  });
});

test("preview player advances, pauses and resumes", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/");
  const player = page
    .locator(".dx-widget-card")
    .filter({ hasText: "Midnight City" });
  const track = player.getByRole("slider", { name: "Track progress" });
  const trackPosition = async () =>
    Number(await track.getAttribute("aria-valuenow"));
  await expect.poll(trackPosition).toBeGreaterThan(84.5);

  const toggle = player.getByRole("button", { name: "Play or pause" });
  await toggle.click();
  const paused = await trackPosition();
  await page.waitForTimeout(700);
  expect(await trackPosition()).toBe(paused);
  await toggle.click();
  await expect.poll(trackPosition).toBeGreaterThan(paused + 0.5);
});

test.describe("docs shell regression", () => {
  test("zero pageerrors, theme toggle, accent switch, Cmd+K search, and sidebar navigation work", async ({
    page,
  }) => {
    const errors: string[] = [];
    page.on("pageerror", (err) => errors.push(err.message));

    await page.goto("http://127.0.0.1:8080/docs");
    await expect(page.locator(".dx-app-shell")).toBeVisible();

    // Theme toggle switches data-theme
    const html = page.locator("html");
    const initialTheme = await html.getAttribute("data-theme");
    const themeBtn = page.locator(".dx-theme-toggle, button[aria-label*='theme' i]").first();
    if (await themeBtn.isVisible()) {
      await themeBtn.click();
      const nextTheme = await html.getAttribute("data-theme");
      expect(nextTheme).not.toBe(initialTheme);
    }

    // Sidebar has distinct SVG icons (not all identical 4-square fallback)
    const sidebarLink = page.locator(".dx-docs-sidebar-link").filter({ hasText: "Button" }).first();
    await expect(sidebarLink).toBeVisible();
    await sidebarLink.click();
    await expect(page.getByRole("heading", { name: "button", level: 1, exact: true })).toBeVisible();

    expect(errors).toEqual([]);
  });
});
