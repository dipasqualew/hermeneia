import { expect, test } from "@playwright/test";

test("follows both warrants between two sentences, and back", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: /The climb/ }).click();
  await page.getByRole("button", { name: "Open a copy" }).click();
  await expect(page.getByLabel("File text")).toHaveValue(/stops_hearing/);
  await page.getByRole("button", { name: "Read the passage" }).click();

  const passage = page.getByRole("group", { name: "Passage" });
  const selection = page.getByRole("region", { name: "Selection" });
  await passage.getByRole("button", { name: /^He looked back/ }).click({ timeout: 60_000 });
  await selection.getByRole("button", { name: "A4", exact: true }).click();
  const support = selection.getByRole("list", { name: "Grounds and evidence" });
  await expect(support).toContainText("fear_of_loss");
  await expect(support).toContainText("need_to_see");
  await expect(passage.locator("[data-link*=fear_of_loss]")).toHaveText(/could no longer hear/);

  await support.getByRole("button", { name: "A3", exact: true }).first().press("Enter");
  await expect(passage.locator("mark")).toHaveText(/could no longer hear/);
  await expect(selection.getByRole("list", { name: "Where it is used" })).toContainText("need_to_see");
  await selection.getByLabel("Inspect a pair with").click();
  await page.getByRole("option", { name: /^A1/ }).click();
  await expect(selection.getByRole("list", { name: "Pair" })).toContainText("A1 → A3: unassessed");
  await selection.getByRole("button", { name: "Back", exact: true }).click();
  await expect(passage.locator("mark")).toHaveText(/He looked back/);
});
