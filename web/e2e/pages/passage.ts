import { expect, type Page } from "@playwright/test";

export function passage(page: Page) {
  const words = page.getByRole("group", { name: "Passage", exact: true });
  const selection = page.getByRole("region", { name: "Selection" });
  const evidence = selection.getByRole("region", { name: "Evidence" });
  const card = (name: string) => selection.getByRole("article", { name, exact: true });
  const list = (name: string) => selection.getByRole("list", { name, exact: true });
  const selected = words.getByRole("group", { name: /^Selected/ });
  const inspected = words.getByRole("group", { name: /\bInspected[,:]/ });
  const readings = page.getByRole("list", { name: "Readings of the passage" });

  return {
    expectReady: () => expect(selection).toBeVisible({ timeout: 60_000 }),
    selectSentence: (name: RegExp) => words.getByRole("button", { name }).click(),
    expectItem: (name: string) => expect(card(name)).toBeVisible(),
    expectNoItem: (name: string) => expect(card(name)).toHaveCount(0),
    openCard: (name: string) => card(name).getByRole("button", { name, exact: true }).click(),
    openItem: (name: string | RegExp) => selection.getByRole("button", { name, exact: true }).click(),
    expectSelection: (text: string) => expect(selection).toContainText(text),
    expectSelected: (text: string | RegExp | string[]) => expect(selected).toHaveText(text),
    expectInspected: (text: string | string[]) => expect(inspected).toHaveText(text),
    expectList: (name: string, text: string) => expect(list(name)).toContainText(text),

    expectReadings: (text: string) => expect(readings).toContainText(text),
    switchTo: (name: string) => readings.getByRole("button", { name, exact: true }).click(),
    compareWith: (name: string) => readings.getByRole("button", { name: `Compare with ${name}` }).click(),

    /** Moves with Tab alone, as far as the control, and presses Enter. */
    async pressOn(name: string | RegExp, within?: "Where it is used" | "Grounds available" | "Lean") {
      const place =
        within === "Lean"
          ? evidence
          : within === "Where it is used"
            ? list(within)
            : within
              ? selection.getByRole("group", { name: within, exact: true })
              : page;
      const target = place.getByRole("button", { name, exact: true }).first();
      await expect(target).toBeVisible();
      for (let presses = 0; presses < 400; presses++) {
        if (await target.evaluate((element) => element === document.activeElement)) {
          return page.keyboard.press("Enter");
        }
        await page.keyboard.press("Tab");
      }
      throw new Error(`Tab never reaches ${name}`);
    },

    async openInGroup(group: RegExp, name: string) {
      await page.getByRole("button", { name: group }).click();
      await page
        .getByRole("article", { name, exact: true })
        .getByRole("button", { name, exact: true })
        .click();
    },

    async followUse(name: string) {
      await selection.getByRole("group", { name: "Uses", exact: true })
        .getByRole("button", { name, exact: true }).click();
    },

    async expectLink(label: RegExp, text: RegExp) {
      await expect(words.getByRole("group", { name: label })).toHaveText(text);
    },

    async followGround(warrant: string, name: string) {
      await list("Grounds and evidence")
        .getByRole("listitem", { name: warrant, exact: true })
        .getByRole("button", { name, exact: true })
        .press("Enter");
    },

    async inspectPair(name: RegExp) {
      await selection.getByLabel("Inspect a pair with").click();
      await page.getByRole("option", { name }).click();
    },

    expectEvidence: (text: string) => expect(evidence).toContainText(text),
    inspectEvidence: (name: RegExp) => evidence.getByRole("button", { name }).click(),
    expectInputs: (steps: RegExp[]) => expect(list("Inputs").getByRole("button")).toHaveText(steps),

    async followDependency(name: string) {
      await evidence.getByRole("group", { name: "Waits for" })
        .getByRole("button", { name, exact: true }).click();
    },

    async showLean(file: RegExp, expected: string) {
      await evidence.getByRole("button", { name: file }).click();
      const current = evidence.getByRole("listitem", { name: /^Current Lean line / });
      await expect(current).toHaveAttribute("aria-current", "true");
      await expect(current).toContainText(expected);
    },

    async inspectLine(line: number) {
      await evidence.getByRole("button", { name: `Lean line ${line}`, exact: true }).click();
    },

    async showFormulas() {
      await page.getByRole("button", { name: "With formulas" }).click();
    },

    expectPassage: (text: string) => expect(words).toContainText(text),

    async selectWords(name: RegExp) {
      const quote = words.getByRole("group", { name });
      // Centre the quote to avoid scrolling during a drag. A link label can wrap
      // onto a line of its own, so measure only the words within the quote.
      await quote.evaluate((element) => element.scrollIntoView({ block: "center" }));
      const [from, to] = await quote.evaluate((element) => {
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
    },
  };
}
