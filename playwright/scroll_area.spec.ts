import { test, expect } from "@playwright/test";

const URL = "http://127.0.0.1:8080/component/?name=scroll_area&";

test.describe("ScrollArea", () => {
  test("renders scrollable viewport and supports programmatic and keyboard scrolling", async ({
    page,
  }) => {
    await page.goto(URL);
    const frame = page.locator(".dx-component-preview-frame").first();
    await expect(frame.getByText("Release History")).toBeVisible({ timeout: 30000 });

    const scroller = frame.locator('[data-scroll-direction="vertical"]').first();
    await expect(scroller).toBeVisible();
    await expect(scroller).toHaveAttribute("tabindex", "0");

    const overflow = await scroller.evaluate(
      (el) => el.scrollHeight > el.clientHeight
    );
    expect(overflow).toBe(true);

    await scroller.click();
    await expect(scroller).toBeFocused();
    await page.keyboard.press("PageDown");

    await expect
      .poll(async () => scroller.evaluate((el) => el.scrollTop), {
        timeout: 5000,
      })
      .toBeGreaterThan(0);

    await scroller.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    await expect(frame.getByText("v0.7.7")).toBeVisible();
  });
});
