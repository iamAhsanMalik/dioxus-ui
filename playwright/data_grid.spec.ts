import { test, expect } from "@playwright/test";

test.describe("DataGrid", () => {
  test("supports sorting, filtering, pagination, selection, keyboard nav, inline edit, and CSV export", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:8080/component/?name=data_grid&", {
      timeout: 20 * 60 * 1000,
      waitUntil: "networkidle",
    });

    const frame = page.locator("#component-preview-frame").first();
    const grid = frame.getByRole("grid").first();
    await expect(grid).toBeVisible();
    await expect(grid).toHaveAttribute("aria-multiselectable", "true");

    // Pagination: 6 rows with page_size 4 -> 4 body rows on page 1, 2 on page 2.
    const bodyRows = grid.locator('[data-slot="data-grid-body"] [role="row"]');
    await expect(bodyRows).toHaveCount(4);

    const nextBtn = frame.locator('[data-slot="data-grid-pagination-next"]').first();
    const prevBtn = frame.locator('[data-slot="data-grid-pagination-prev"]').first();
    await expect(nextBtn).toBeEnabled();
    await expect(async () => {
      await nextBtn.click();
      await expect(bodyRows).toHaveCount(2, { timeout: 1500 });
    }).toPass({ timeout: 15000 });
    await prevBtn.click();
    await expect(bodyRows).toHaveCount(4);

    // Sorting: click "Name" column header -> ascending puts Alice first.
    const nameHeader = grid.getByRole("columnheader", { name: "Name" });
    await nameHeader.click();
    await expect(nameHeader).toHaveAttribute("aria-sort", "ascending");
    await expect(bodyRows.first()).toContainText("Alice");

    // Click again -> descending puts Fiona first.
    await nameHeader.click();
    await expect(nameHeader).toHaveAttribute("aria-sort", "descending");
    await expect(bodyRows.first()).toContainText("Fiona");

    // Search filtering: filter to "Designer" -> only Alice remains.
    const search = frame.locator('[data-slot="data-grid-search"]').first();
    await search.fill("Designer");
    await expect(bodyRows).toHaveCount(1);
    await expect(bodyRows.first()).toContainText("Alice");
    await search.fill("");
    await expect(bodyRows).toHaveCount(4);

    // Row selection: click first body row checkbox -> aria-selected="true".
    const firstRow = bodyRows.first();
    const firstCheckbox = firstRow.locator('input[type="checkbox"]');
    await firstCheckbox.click();
    await expect(firstRow).toHaveAttribute("aria-selected", "true");

    // Keyboard arrow navigation across gridcells.
    const firstEditableCell = firstRow.locator('[data-slot="data-grid-editable-cell"]').first();
    await firstEditableCell.click();
    await page.keyboard.press("ArrowDown");
    const secondRow = bodyRows.nth(1);
    await expect(secondRow.locator('[data-kbd-focus="true"]')).toHaveCount(1);

    // Inline cell editing: double-click editable Name cell, type new name, press Enter.
    await firstEditableCell.dblclick();
    const editor = frame.locator('[data-slot="data-grid-cell-editor"]').first();
    await expect(editor).toBeVisible();
    await editor.fill("Fiona Updated");
    await editor.press("Enter");
    await expect(frame.locator("[data-grid-last-edit]").first()).toContainText("Fiona Updated");

    // CSV export button is rendered and clickable.
    const exportBtn = frame.getByRole("button", { name: "Export CSV" }).first();
    await expect(exportBtn).toBeVisible();
    await expect(exportBtn).toBeEnabled();
  });
});
