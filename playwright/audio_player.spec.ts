import { test, expect } from "@playwright/test";

test("AudioPlayer renders playlist tracks and playback controls", async ({ page }) => {
  await page.goto("http://127.0.0.1:8080/component/?name=audio_player&");
  const frame = page.locator("#component-preview-frame").first();
  await expect(frame.getByText("Designing Zero-Allocation Virtual Lists").first()).toBeVisible({ timeout: 30000 });
  await expect(frame.getByText("WAI-ARIA Patterns for Keyboard-First UIs").first()).toBeVisible();
  await expect(frame.locator('[data-slot="audio-player"], .dx-audio-player').first()).toBeVisible();
});
