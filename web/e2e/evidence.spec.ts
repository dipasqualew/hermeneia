import { expect, test, type Page } from "@playwright/test";

async function read(page: Page, example: RegExp, text: RegExp) {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: example }).click();
  await page.getByRole("button", { name: "Open a copy" }).click();
  await expect(page.getByLabel("File text")).toHaveValue(text);
  await page.getByRole("button", { name: "Read the passage" }).click();
  await expect(page.getByRole("region", { name: "Selection" })).toBeVisible({ timeout: 60_000 });
}

test("follows Plato's two outcomes down to their Lean lines, and back", async ({ page }) => {
  await read(page, /he is your father/, /YourFather/);
  const passage = page.getByRole("group", { name: "Passage" });
  const selection = page.getByRole("region", { name: "Selection" });
  const evidence = selection.getByRole("region", { name: "Evidence" });
  await passage.getByRole("button", { name: /^Then he is a father/ }).click();
  await selection.getByRole("button", { name: "a_father_and_yours", exact: true }).first().click();
  await expect(evidence).toContainText("Evidence · verified");
  await evidence.getByRole("button", { name: /^step both:/ }).click();
  await expect(evidence).toContainText("Applies andIntro");
  await expect(evidence.getByRole("list", { name: "Inputs" }).getByRole("button")).toHaveText([
    /^step a_father:/,
    /^step yours:/,
  ]);
  await expect(passage.locator("[data-inspected]").first()).toHaveText("You say that you have a dog.");

  await evidence.getByRole("button", { name: /^Show 1-YourFather/ }).click();
  const lean = evidence.getByRole("list", { name: /by_a_puppy\.lean/ });
  await expect(lean.locator("[aria-current]")).toContainText("andIntro");
  await lean.getByRole("button", { name: "Lean line 19" }).click();
  await expect(passage.locator("[data-inspected]")).toHaveText("Then he is a father, and he is yours");

  await passage.getByRole("button", { name: /^Then he is a father/ }).click();
  await selection.getByRole("button", { name: "your_father", exact: true }).first().click();
  await expect(evidence).toContainText("Evidence · unwarranted_in_scope");
  await expect(evidence.getByRole("list", { name: "Facts" })).toContainText("fact Owns(owner, dog)");
  await evidence.getByRole("button", { name: /^fact FatherOf\(man, owner\)/ }).click();
  await evidence.getByRole("button", { name: /^Show 2-YourFather/ }).click();
  const model = evidence.getByRole("list", { name: /an_ordinary_household\.lean/ });
  await expect(model.locator("[aria-current]")).toContainText('["man", "owner"]');
  await model.getByRole("button", { name: "Lean line 21" }).click();
  await expect(passage.locator("[data-inspected]")).toHaveText("ergo, he is your father");
});

test("traces a waiting claim to the rejected step", async ({ page }) => {
  await read(page, /Voyage/, /sought/);
  const selection = page.getByRole("region", { name: "Selection" });
  const evidence = selection.getByRole("region", { name: "Evidence" });
  await page.getByText(/^Claims \(/).click();
  await page.getByRole("button", { name: "sought", exact: true }).first().click();
  for (const claim of ["missed", "away"]) {
    await expect(evidence).toContainText("Evidence · unresolved");
    const waits = evidence.getByText("Waits for", { exact: true }).locator("..");
    await waits.getByRole("button", { name: claim, exact: true }).click();
  }
  await expect(evidence).toContainText("Evidence · rejected_step");
  await expect(evidence).toContainText("rejected here");
});
