import { test, expect } from "@playwright/test";

test("TreeView supports expand/collapse, keyboard arrows, and selection", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=tree_view&", {
    timeout: 20 * 60 * 1000,
  });
  const frame = page.locator("#component-preview-frame").first();

  const tree = frame.getByRole("tree");
  await expect(tree).toBeVisible();

  // "src" starts expanded, "docs" starts collapsed.
  const srcItem = tree.locator('[data-tree-item][data-value="src"]');
  const docsItem = tree.locator('[data-tree-item][data-value="docs"]');
  await expect(srcItem).toHaveAttribute("aria-expanded", "true");
  await expect(docsItem).toHaveAttribute("aria-expanded", "false");

  // Keyboard ArrowRight expands "docs", ArrowLeft collapses it.
  const docsTrigger = docsItem.locator("> [data-tree-trigger]");
  await docsTrigger.focus();
  await page.keyboard.press("ArrowRight");
  await expect(docsItem).toHaveAttribute("aria-expanded", "true");
  await expect(tree).toContainText("guide.md");

  await page.keyboard.press("ArrowLeft");
  await expect(docsItem).toHaveAttribute("aria-expanded", "false");

  // Click leaf node "main.rs" selects it.
  const mainTrigger = tree.locator('[data-tree-item][data-value="src/main.rs"] > [data-tree-trigger]');
  await mainTrigger.click();
  await expect(frame.locator("[data-tree-selected]")).toContainText("src/main.rs");
});
