import { expect, type Page } from "@playwright/test";

export function translation(page: Page) {
  const readings = page.getByRole("list", { name: "Readings found" });
  const button = (name: string) => page.getByRole("button", { name, exact: true });

  async function tools() {
    if (!(await button("Prepare a translation").isVisible())) await button("More tools").click();
  }

  return {
    async listReadings(folder: string) {
      await tools();
      await button("Choose a reading").click();
      await page.getByLabel("Folder to search").click();
      await page.getByRole("option", { name: folder, exact: true }).click();
      await button("List").click();
    },

    expectReadings: (names: RegExp[]) => expect(readings.getByRole("button")).toHaveText(names),
    expectWarning: (text: string) =>
      expect(page.getByRole("alert", { name: "Lookup warnings" })).toContainText(text),

    async chooseReading(name: RegExp, disable: string) {
      await readings.getByRole("button", { name }).click();
      // The rule changes only after the server returns the updated reading.
      const rule = page.getByRole("checkbox", { name: disable, exact: true });
      await expect(rule).toBeChecked();
      await rule.click();
      await expect(rule).not.toBeChecked();
      const settings = button("Run settings");
      if ((await settings.getAttribute("aria-expanded")) !== "true") await settings.click();
      await expect(page.getByLabel("Disabled rules")).toHaveValue(disable);
    },

    async lookUp(words: string, folders: string[]) {
      await tools();
      await button("Look up a sense").click();
      for (const folder of folders) {
        await page.getByLabel("Folders of modules").click();
        await page.getByRole("option", { name: folder, exact: true }).click();
      }
      await page.getByLabel("Words to look up").fill(words);
      await button("Search").click();
    },

    async openUse(sense: string, use: string) {
      await page
        .getByRole("article", { name: sense })
        .getByRole("button", { name: use, exact: true })
        .click();
    },

    async makePacket({ typed = false } = {}) {
      await tools();
      await button("Prepare a translation").click();
      if (typed) await page.getByRole("checkbox", { name: "Ask for typed modules" }).check();
      await button("Make the packet").click();
    },

    async expectPacket(args: string, text: string) {
      const packet = page.getByRole("region", { name: `hermeneia packet ${args}`, exact: true });
      await expect(packet).toContainText(text);
    },

    async savePacket(path: string) {
      await button("Save packet").click();
      await expect(page.getByRole("status", { name: "Workspace notice" })).toContainText(
        `Saved ${path}.`,
      );
    },

    async importReply(path: string) {
      const chooser = page.waitForEvent("filechooser");
      await button("Import a reply or its modules").click();
      await (await chooser).setFiles(path);
    },

    async chooseCheck(name: string) {
      await page
        .getByRole("list", { name: "Checks" })
        .getByRole("button", { name, exact: true })
        .click();
    },

    async openReview(name: string) {
      await page
        .getByRole("list", { name: "Copy to review" })
        .getByRole("button", { name, exact: true })
        .click();
      await expect(page.getByRole("heading", { name: `reviewed/${name}` })).toBeVisible();
    },
  };
}
