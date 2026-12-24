import { test, expect } from "@playwright/test";

test("Resizable resizes panels via keyboard arrows and pointer drag", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=resizable&", {
    timeout: 20 * 60 * 1000,
    waitUntil: "networkidle",
  });
  const frame = page.locator("#component-preview-frame").first();

  const handle = frame.locator('[data-panel-handle][role="separator"]');
  await expect(handle).toBeVisible();
  const initial = Number(await handle.getAttribute("aria-valuenow"));
  expect(initial).toBe(50);

  // Keyboard resize (retry until WASM hydration attaches onkeydown).
  await expect(async () => {
    await handle.focus();
    await page.keyboard.press("ArrowRight");
    const val = Number(await handle.getAttribute("aria-valuenow"));
    expect(val).toBeGreaterThan(initial);
  }).toPass({ timeout: 15000 });

  const afterRight = Number(await handle.getAttribute("aria-valuenow"));

  await page.keyboard.press("ArrowLeft");
  await expect
    .poll(async () => Number(await handle.getAttribute("aria-valuenow")))
    .toBeLessThan(afterRight);
  const afterLeft = Number(await handle.getAttribute("aria-valuenow"));

  // Pointer drag resize.
  const box = await handle.boundingBox();
  expect(box).not.toBeNull();
  if (box) {
    const startX = box.x + box.width / 2;
    const startY = box.y + box.height / 2;
    await page.mouse.move(startX, startY);
    await page.mouse.down();
    await page.mouse.move(startX + 48, startY, { steps: 6 });
    await page.mouse.up();
  }
  await expect
    .poll(async () => Number(await handle.getAttribute("aria-valuenow")))
    .toBeGreaterThan(afterLeft);
});
