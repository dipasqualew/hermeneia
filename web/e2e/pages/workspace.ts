import { expect, type Page } from "@playwright/test";
import { passage } from "./passage.ts";
import { reports } from "./readings.ts";
import { translation } from "./translation.ts";

export function workspace(page: Page) {
  const editor = page.getByRole("textbox", { name: "File text" });
  const disabled = page.getByRole("textbox", { name: "Disabled rules" });
  const result = page.getByRole("region", { name: "Run", exact: true });
  const command = result.getByRole("region", { name: "Command" });
  const stdout = result.getByRole("region", { name: "stdout" }).getByRole("code");
  async function choose(label: string, option: string | RegExp) {
    await page.getByRole("combobox", { name: label, exact: true }).click();
    await page.getByRole("option", { name: option, exact: true }).click();
  }

  return {
    translation: translation(page),
    reports: reports(page),
    choose,
    setReading: (path: string) => page.getByRole("combobox", { name: "Reading", exact: true }).fill(path),

    async openCopy(example: RegExp, contents: RegExp) {
      await page.goto("/");
      await choose("Example", example);
      await page.getByRole("button", { name: "Open a copy" }).click();
      await expect(editor).toHaveValue(contents);
    },

    async readPassage() {
      await page.getByRole("button", { name: "Read the passage" }).click();
      const review = passage(page);
      await review.expectReady();
      return review;
    },

    async openFile(path: string) {
      await page.getByRole("list", { name: "Workspace files" })
        .getByRole("button", { name: path, exact: true }).click();
      await expect(page.getByRole("heading", { name: path })).toBeVisible();
    },

    expectSource: (name: RegExp) => expect(page.getByRole("heading", { name })).toBeVisible(),
    expectText: (pattern: string | RegExp) => expect(editor).toHaveValue(pattern),
    expectReadOnly: () => expect(editor).not.toBeEditable(),
    text: () => editor.inputValue(),
    edit: (value: string) => editor.fill(value),
    disableRules: (names: string) => disabled.fill(names),

    async run(exitCode = 0) {
      await page.getByRole("button", { name: "Run", exact: true }).click();
      await expect(result.getByRole("alert")).toContainText(`Exit code ${exitCode}`, { timeout: 60_000 });
    },

    expectCommand: (args: string) => expect(command).toContainText(args),
    expectCommandWithout: (args: string) => expect(command).not.toContainText(args),
    expectResult: (text: string) => expect(result).toContainText(text),

    async report() {
      const { atoms, relationships } = JSON.parse((await stdout.textContent())!);
      return { atoms, kinds: relationships.map(({ kind }: { kind: string }) => kind) };
    },

    async openDiagnostic() {
      await result.getByRole("list", { name: "Diagnostics" }).getByRole("button").click();
    },

    async runId() {
      const heading = await result.getByRole("heading").innerText();
      return heading.replace(/^Run /, "");
    },

    async reopenRun(id: string) {
      await page.getByRole("list", { name: "Runs" }).getByRole("button", { name: id }).click();
      await expect(result.getByRole("heading")).toHaveText(`Run ${id}`);
    },
  };
}
