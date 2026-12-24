import { expect, test } from "@playwright/test";

test("reads the dialogue beside what was made of it", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: /he is your father/ }).click();
  await page.getByRole("button", { name: "Open a copy" }).click();
  await expect(page.getByLabel("File text")).toHaveValue(/YourFather/);
  await page.getByRole("button", { name: "Read the passage" }).click();

  const passage = page.getByRole("group", { name: "Passage" });
  const selection = page.getByRole("region", { name: "Selection" });
  await passage.getByRole("button", { name: /^Then he is a father/ }).click({ timeout: 60_000 });
  await expect(selection.locator("button", { hasText: "a_father_and_yours" })).toBeVisible();
  await expect(selection).toContainText("“, and the puppies are your brothers.”");

  await selection.getByRole("button", { name: "your_father", exact: true }).click();
  await expect(passage.locator("mark")).toHaveText("ergo, he is your father");
  await expect(selection).toContainText("FatherOf(the_dog, ctesippus)");
  await expect(selection).toContainText("The disputed step.");
  await selection.getByRole("button", { name: "FatherOf", exact: true }).click();
  await expect(selection).toContainText("primitive FatherOf(father: Creature, child: Creature)");
  await selection.getByRole("button", { name: "Back" }).click();
  await expect(passage.locator("mark")).toHaveText("ergo, he is your father");

  await selection.getByRole("button", { name: "dog_is_yours" }).first().click();
  await expect(passage.locator("mark")).toHaveText([
    "You say that you have a dog.",
    "And is he not yours?",
    "To be sure he is.",
  ]);
  await selection.getByRole("button", { name: /Euthydemus\.Dog\.hn:14/ }).click();
  await expect(page.getByRole("heading", { name: /Euthydemus\.Dog\.hn, line 14/ })).toBeVisible();
  await expect(passage.locator("mark")).toHaveCount(3);

  // Selected words open only what overlaps them.
  const words = passage.getByText("ergo, he is your father", { exact: true });
  // Away from the edge of the box, where a browser scrolls during a drag.
  await words.evaluate((element) => element.scrollIntoView({ block: "center" }));
  // The words themselves, since a label before them can wrap onto a line of its own.
  const [from, to] = await words.evaluate((element) => {
    const range = document.createRange();
    range.selectNodeContents(element);
    const lines = [...range.getClientRects()];
    const [first, last] = [lines[0]!, lines.at(-1)!];
    return [
      { x: first.left + 1, y: first.top + first.height / 2 },
      { x: last.right - 1, y: last.top + last.height / 2 },
    ] as const;
  });
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps: 5 });
  await page.mouse.up();
  await expect(passage.locator("mark")).toHaveText("ergo, he is your father");
  await expect(selection.locator("button", { hasText: /^your_father$/ })).toBeVisible();
  await expect(selection.locator("button", { hasText: "a_father_and_yours" })).toHaveCount(0);

  await page.getByRole("button", { name: "With formulas" }).click();
  await expect(passage).toContainText("claim your_father: FatherOf(the_dog, ctesippus)");
});
