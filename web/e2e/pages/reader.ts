import { expect, type Page } from "@playwright/test";

/** The library, the cover of an imported file and the book itself. */
export function reader(page: Page) {
  const text = page.getByRole("article", { name: "Text", exact: true });
  const notes = page.getByRole("complementary", { name: "Notes" });
  const list = (name: string) => notes.getByRole("list", { name, exact: true });

  return {
    async import(paths: string[]) {
      await page.goto("/");
      const chooser = page.waitForEvent("filechooser");
      await page.getByRole("button", { name: "Import file", exact: true }).click();
      await (await chooser).setFiles(paths);
    },
    compile: () => page.getByRole("button", { name: "Compile", exact: true }).click(),
    async open(title: RegExp) {
      await page.goto("/");
      await page.getByRole("list", { name: "Texts to begin with" }).getByRole("button", { name: title }).click();
    },
    expectTitle: (title: string) =>
      expect(page.getByRole("main").getByRole("heading", { name: title, level: 1 })).toBeVisible(),
    expectText: (words: string) => expect(text).toContainText(words),
    expectChecked: () => expect(notes.getByRole("status")).toBeHidden({ timeout: 60_000 }),
    expectTally: (tone: string, count: number) =>
      expect(list("The whole text").getByRole("button", { name: tone })).toHaveText(`${tone}${count}`),
    expectOnPage: (words: string) => expect(list("On this page")).toContainText(words),
    select: (words: RegExp) => text.getByRole("button", { name: words }).click(),
    expectSelected: (words: string) =>
      expect(text.getByRole("button", { name: `Selected: ${words}`, exact: true })).toBeVisible(),
    expectGround: (words: string) =>
      expect(text.getByRole("button", { name: `Rests on this: ${words}`, exact: true })).toBeVisible(),
    expectNote: (words: string) => expect(notes).toContainText(words),
    follow: (from: string, words: RegExp) => list(from).getByRole("button", { name: words }).click(),
    back: () => notes.getByRole("button", { name: "Back", exact: true }).click(),
    press: (key: string) => page.keyboard.press(key),
    async showFormal(evidence: string) {
      await notes.getByText("In formal terms").click();
      await expect(notes.getByRole("region", { name: "Evidence" })).toContainText(evidence);
    },
    reload: () => page.reload(),
    async expectOnShelf(title: string) {
      await page.goto("/");
      await expect(page.getByRole("list", { name: "Continue reading" }).getByRole("link", { name: title })).toBeVisible();
    },
  };
}
