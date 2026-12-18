import { test, expect } from "@playwright/test";

test("Resizable resizes panels via keyboard arrows and pointer drag", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=resizable&", {
    timeout: 20 * 60 * 1000,
  });

  const handle = page.locator('[data-panel-handle][role="separator"]');
  await expect(handle).toBeVisible();
  const initial = Number(await handle.getAttribute("aria-valuenow"));
  expect(initial).toBe(50);

  // Keyboard resize.
  await handle.focus();
  await page.keyboard.press("ArrowRight");
  const afterRight = Number(await handle.getAttribute("aria-valuenow"));
  expect(afterRight).toBeGreaterThan(initial);

  await page.keyboard.press("ArrowLeft");
  const afterLeft = Number(await handle.getAttribute("aria-valuenow"));
  expect(afterLeft).toBeLessThan(afterRight);

  // Pointer drag resize.
  const box = await handle.boundingBox();
  expect(box).not.toBeNull();
  if (box) {
    const startX = box.x + box.width / 2;
    const startY = box.y + box.height / 2;
    await page.mouse.move(startX, startY);
    await page.mouse.down();
    await page.mouse.move(startX + 48, startY, { steps: 5 });
    await page.mouse.up();
  }
  const afterDrag = Number(await handle.getAttribute("aria-valuenow"));
  expect(afterDrag).toBeGreaterThan(afterLeft);
});
