import { expect, type Page } from "@playwright/test";

/** Replaying entries, switching between readings of a passage and opening saved reports. */
export function readings(page: Page) {
  const run = page.getByRole("region", { name: "Run", exact: true });
  const reports = run.getByRole("region", { name: "Reports" });
  const selection = page.getByRole("region", { name: "Selection" });
  const list = page.getByRole("list", { name: "Readings of the passage" });
  const choose = async (label: string, option: string) => {
    await page.getByRole("combobox", { name: label, exact: true }).click();
    await page.getByRole("option", { name: option, exact: true }).click();
  };

  return {
    choose,
    async openCopy(example: RegExp, entry: RegExp) {
      await page.goto("/");
      await page.getByRole("combobox", { name: "Example" }).click();
      await page.getByRole("option", { name: example }).click();
      await page.getByRole("button", { name: "Open a copy" }).click();
      await expect(page.getByRole("textbox", { name: "File text" })).toHaveValue(entry);
    },
    async run(exitCode: number) {
      await page.getByRole("button", { name: "Run", exact: true }).click();
      await expect(run.getByRole("alert")).toContainText(`Exit code ${exitCode}`, { timeout: 60_000 });
    },
    expectRun: (text: string) => expect(run).toContainText(text),
    async keep(report: string) {
      const kept = page.getByRole("alert").filter({ hasText: /^Kept / });
      await reports.getByRole("button", { name: `Keep ${report}`, exact: true }).click();
      return (await kept.innerText()).match(/^Kept (\S+)\. /)![1]!;
    },
    openReport: (path: string) =>
      reports.getByRole("button", { name: `Open ${path}`, exact: true }).click(),
    expectPage: (path: string, name: RegExp) =>
      expect(
        page.getByTitle(`Page ${path}`).contentFrame().getByRole("link", { name }).first(),
      ).toBeVisible(),
    async download(path: string, to: string) {
      const saving = page.waitForEvent("download");
      await reports.getByRole("link", { name: path, exact: true }).click();
      await (await saving).saveAs(to);
    },
    async readPassage() {
      await page.getByRole("button", { name: "Read the passage" }).click();
      await expect(selection).toBeVisible({ timeout: 60_000 });
    },
    setReading: (path: string) => page.getByRole("combobox", { name: "Reading", exact: true }).fill(path),
    selectSentence: (words: RegExp) =>
      page.getByRole("group", { name: "Passage" }).getByRole("button", { name: words }).click(),
    openGroup: (name: RegExp) => page.getByRole("button", { name }).click(),
    openItem: (name: string) => page.getByRole("button", { name, exact: true }).first().click(),
    select: (name: string) => selection.getByRole("button", { name, exact: true }).first().click(),
    expectSelection: (text: string) => expect(selection).toContainText(text),
    expectReadings: (text: string) => expect(list).toContainText(text),
    switchTo: (name: string) => list.getByRole("button", { name, exact: true }).click(),
    compareWith: (name: string) => list.getByRole("button", { name: `Compare with ${name}` }).click(),
  };
}
