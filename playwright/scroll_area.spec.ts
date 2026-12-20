import { test, expect } from "@playwright/test";

const URL = "http://127.0.0.1:8080/component/?name=scroll_area&";

test.describe("ScrollArea", () => {
  test("renders scrollable viewport and supports programmatic and keyboard scrolling", async ({
    page,
  }) => {
    await page.goto(URL);
    const frame = page.locator(".dx-component-preview-frame").first();
    const scroller = frame.locator('[data-scroll-direction="vertical"]').first();
    await expect(scroller).toBeVisible();
    await expect(scroller).toHaveAttribute("tabindex", "0");

    const overflow = await scroller.evaluate(
      (el) => el.scrollHeight > el.clientHeight
    );
    expect(overflow).toBe(true);

    await scroller.focus();
    await expect(scroller).toBeFocused();
    await page.keyboard.press("PageDown");

    const afterKey = await scroller.evaluate((el) => el.scrollTop);
    expect(afterKey).toBeGreaterThan(0);

    await scroller.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await expect(frame.getByText("Scrollable content item 20")).toBeVisible();
  });
});
