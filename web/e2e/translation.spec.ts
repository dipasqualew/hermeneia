import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";

async function openCopy(page: Page, example: RegExp) {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: example }).click();
  await page.getByRole("button", { name: "Open a copy" }).click();
  await expect(page.getByLabel("File text")).toBeVisible();
}
const run = (page: Page) => page.getByRole("button", { name: "Run", exact: true }).click();
const result = (page: Page) => page.getByRole("region", { name: "Run", exact: true });

test("carries a reading from the list to a packet and a run", async ({ page }) => {
  await openCopy(page, /The climb/);
  await page.getByRole("button", { name: "Choose a reading" }).click();
  await page.getByLabel("Folder to search").click();
  await page.getByRole("option", { name: "fixtures/three-readings", exact: true }).click();
  await page.getByRole("button", { name: "List", exact: true }).click();
  const readings = page.getByRole("list", { name: "Readings found" }).getByRole("button");
  await expect(readings).toHaveText([/^orpheus/, /^cause/, /^motive/, /^symbol/]);
  await expect(page.getByRole("alert")).toContainText("Limits.JointPremises.hn");
  await readings.filter({ hasText: /^motive/ }).click();
  await page.getByRole("checkbox", { name: "need_to_see" }).click();
  await expect(page.getByLabel("Disabled rules")).toHaveValue("need_to_see");

  const command = "--hermeneutic fixtures/three-readings/Readings.Motive.hn --disable-rule need_to_see";
  await page.getByRole("button", { name: "Prepare a translation" }).click();
  await page.getByRole("button", { name: "Make the packet" }).click();
  await expect(page.getByRole("region", { name: `hermeneia packet ${command}` })).toContainText(
    "hermeneutic motive 1",
  );
  await run(page);
  await expect(result(page).getByRole("alert")).toContainText("Exit code 0");
  await expect(page.getByRole("region", { name: "Command" })).toContainText(command);
});

test("finds two senses of the possessive and opens their uses", async ({ page }) => {
  await openCopy(page, /he is your father/);
  await page.getByRole("button", { name: "Look up a sense" }).click();
  for (const folder of ["library", "fixtures/euthydemus"]) {
    await page.getByLabel("Folders of modules").click();
    await page.getByRole("option", { name: folder, exact: true }).click();
  }
  await page.getByLabel("Words to look up").fill("possessive");
  await page.getByRole("button", { name: "Search" }).click();
  await page
    .getByRole("article", { name: "Std.Ownership.Owns" })
    .getByRole("button", { name: "Euthydemus.Dog.dog_is_yours" })
    .click();
  await expect(page.getByRole("heading", { name: /Euthydemus\.Dog\.hn, line 14/ })).toBeVisible();
  await page
    .getByRole("article", { name: "Std.Kinship.FatherOf" })
    .getByRole("button", { name: "Euthydemus.Dog.your_father" })
    .click();
  await expect(page.getByRole("heading", { name: /Euthydemus\.Dog\.hn, line 25/ })).toBeVisible();
});

test("imports the first attempt at Epictetus and verifies a reviewed copy", async ({ page }) => {
  await openCopy(page, /Epictetus/);
  await page.getByRole("button", { name: "Prepare a translation" }).click();
  await page.getByLabel("Ask for typed modules").check();
  await page.getByRole("button", { name: "Make the packet" }).click();
  await expect(
    page.getByRole("region", { name: "hermeneia packet --typed --hermeneutic classical -I library" }),
  ).toContainText("Std.Kinship");
  await page.getByRole("button", { name: "Save packet" }).click();
  await expect(page.getByText("Saved translations/first/packet.md.")).toBeVisible();

  const reply = "../../fixtures/typed-translations/encheiridion/raw_response.txt";
  await page
    .getByLabel("Import a reply or its modules")
    .last()
    .setInputFiles(join(import.meta.dirname, reply));
  const checks = page.getByRole("list", { name: "Checks" });
  await checks.getByText("check-sources original/Encheiridion5.WithSocrates.hn").click();
  await run(page);
  await expect(result(page)).toContainText("Source fidelity: passed");

  await page
    .getByRole("list", { name: "Copy to review" })
    .getByText("Encheiridion5.WithSocrates.hn")
    .click();
  const text = page.getByLabel("File text");
  await expect(text).toHaveValue(/typed module Encheiridion5.WithSocrates/);
  await text.fill(`${await text.inputValue()}\n# Reviewed\n`);
  await checks.getByText("verify reviewed/Encheiridion5.WithSocrates.hn").click();
  await run(page);
  await expect(result(page)).toContainText("1 verified", { timeout: 60_000 });

  await page
    .getByRole("list", { name: "Workspace files" })
    .getByText("translations/first/original/Encheiridion5.WithSocrates.hn")
    .click();
  await expect(text).not.toHaveValue(/# Reviewed/);
  await expect(text).not.toBeEditable();
});
