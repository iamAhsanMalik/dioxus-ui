import { test, expect } from '@playwright/test';

test('test', async ({ page }) => {
  await page.goto('http://127.0.0.1:8080/component/?name=toast&');
  const frame = page.locator('#component-preview-frame').first();
  // Create a toast
  await frame.getByRole('button', { name: 'Info (60s)' }).click();
  // Create another toast
  await frame.getByRole('button', { name: 'Info (60s)' }).click();
  const toast_close_buttons = page.getByRole('button', { name: 'close' });
  // Hover and close the first toast
  await toast_close_buttons.first().hover();
  await toast_close_buttons.first().click();
  await expect(toast_close_buttons).toHaveCount(1);

  // Hover and close the second toast
  await toast_close_buttons.first().hover();
  await toast_close_buttons.first().click();
  await expect(toast_close_buttons).toHaveCount(0);
});
