import { test, expect } from "@playwright/test";

test("Attachment renders file items, upload progress, and removes an item", async ({
  page,
}) => {
  await page.goto("http://127.0.0.1:8080/component/?name=attachment&", {
    timeout: 20 * 60 * 1000,
  });

  const list = page.getByRole("list", { name: "Attachments" });
  const items = list.getByRole("listitem");
  await expect(items).toHaveCount(2);
  await expect(list.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "65");

  await page.getByRole("button", { name: "Remove architecture.pdf" }).click();
  await expect(items).toHaveCount(1);
});
