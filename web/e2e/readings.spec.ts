import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { readings } from "./pages/readings.ts";

test("replays seven checks, and switches between two readings of Aristotle", async ({ page, browser }, info) => {
  test.setTimeout(120_000);
  const app = readings(page);
  await app.openCopy(/seven checks/, /WithExistence/);
  await app.run(0);
  await app.expectRun("unwarranted_in_scope: 3");
  await app.expectRun("verified: 4");
  await app.openReport("YourFather/report.html");
  await app.expectPage("YourFather/report.html", /your_father/);

  await app.choose("Program or entry", "fixtures/aristotle/WithoutExistence.hn");
  await app.readPassage();
  await app.openGroup(/^Claims \(/);
  await app.openItem("some_A_is_B");
  await app.expectSelection("Evidence · unwarranted_in_scope");

  await app.choose("Program or entry", "fixtures/aristotle/WithExistence.hn");
  await app.readPassage();
  await app.expectSelection("Evidence · verified");
  await app.openGroup(/^Editorial additions \(/);
  await app.openItem("some_B_exists");
  await app.expectSelection("It has no source words.");
  await app.select("some_A_is_B");
  await app.expectSelection("Evidence · verified");
  await app.switchTo("WithoutExistence");
  await app.expectSelection("Evidence · unwarranted_in_scope");
  await app.expectSelection("nothing_is_B");

  await app.compareWith("WithExistence");
  await app.expectPage("page.html", /some_B_exists/);
  const saved = info.outputPath("comparison.html");
  await app.download("page.html", saved);
  // A new context without a network stands for a stopped server.
  const offline = await browser.newContext({ offline: true });
  const alone = await offline.newPage();
  await alone.goto(`file://${saved}`);
  await alone.getByRole("link", { name: /some_B_exists/ }).first().click();
  await expect(alone).toHaveURL(/#/);
  await offline.close();
});

test("keeps A3 → A4 in view between two readings of the climb", async ({ page }) => {
  const app = readings(page);
  await app.openCopy(/The climb/, /stops_hearing/);
  await app.readPassage();
  await app.selectSentence(/^He looked back/);
  await app.select("A4");
  await app.expectSelection("fear_of_loss");
  await app.setReading("fixtures/three-readings/Readings.Cause.hn");
  await app.readPassage();
  await app.expectReadings("A3 → A4: fear_of_loss");
  await app.expectSelection("No matching rule in cause v1");
  await app.switchTo("program under Readings.Motive");
  await app.expectSelection("fear_of_loss");
});

test("downloads the CLI difference between two readings of the Ethics", async ({ page }, info) => {
  const app = readings(page);
  await app.openCopy(/Ethics/, /WithPriority/);
  await app.run(0);
  const before = await app.keep("report.json");
  await app.choose("Program or entry", "fixtures/ethics/ReplacePriority.hn");
  await app.run(0);
  await app.expectRun("ReplacePriority");
  const after = await app.keep("report.json");
  expect(after).not.toBe(before);
  await app.choose("Checker", "compare");
  await app.choose("Report", before);
  await app.choose("Compare with", after);
  await app.run(0);
  const saved = info.outputPath("comparison.json");
  await app.download("comparison.json", saved);
  const expected = "../fixtures/ethics/expected.replace-priority.comparison.json";
  expect(readFileSync(saved, "utf8")).toBe(readFileSync(expected, "utf8"));
});
