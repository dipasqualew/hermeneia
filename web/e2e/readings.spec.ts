import { readFileSync } from "node:fs";
import { expect } from "@playwright/test";
import { test } from "./fixtures.ts";
import { followOfflineLink } from "./pages/readings.ts";

test("replays seven checks and compares two readings of Aristotle", async ({ app, browser }, info) => {
  test.setTimeout(120_000);
  await app.openCopy(/seven checks/, /WithExistence/);
  await app.run();
  await app.expectResult("unwarranted_in_scope: 3");
  await app.expectResult("verified: 4");
  await app.reports.open("YourFather/report.html");
  await app.reports.expectLink("YourFather/report.html", /your_father/);

  await app.choose("Program or entry", "fixtures/aristotle/WithoutExistence.hn");
  const review = await app.readPassage();
  await review.openInGroup(/^Claims \(/, "some_A_is_B");
  await review.expectEvidence("Evidence · unwarranted_in_scope");

  await app.choose("Program or entry", "fixtures/aristotle/WithExistence.hn");
  await app.readPassage();
  await review.expectEvidence("Evidence · verified");
  await review.openInGroup(/^Editorial additions \(/, "some_B_exists");
  await review.expectSelection("It has no source words.");
  await review.openItem("some_A_is_B");
  await review.expectEvidence("Evidence · verified");
  await review.switchTo("WithoutExistence");
  await review.expectEvidence("Evidence · unwarranted_in_scope");
  await review.expectSelection("nothing_is_B");

  await review.compareWith("WithExistence");
  await app.reports.expectLink("page.html", /some_B_exists/);
  const saved = info.outputPath("comparison.html");
  await app.reports.download("page.html", saved);
  await followOfflineLink(browser, saved, /some_B_exists/);
});

test("downloads the CLI difference between two readings of the Ethics", async ({ app }, info) => {
  await app.openCopy(/Ethics/, /WithPriority/);
  await app.run();
  const before = await app.reports.keep("report.json");
  await app.choose("Program or entry", "fixtures/ethics/ReplacePriority.hn");
  await app.run();
  await app.expectResult("ReplacePriority");
  const after = await app.reports.keep("report.json");
  expect(after).not.toBe(before);
  await app.choose("Checker", "compare");
  await app.choose("Report", before);
  await app.choose("Compare with", after);
  await app.run();
  const saved = info.outputPath("comparison.json");
  await app.reports.download("comparison.json", saved);
  const expected = "../fixtures/ethics/expected.replace-priority.comparison.json";
  expect(readFileSync(saved, "utf8")).toBe(readFileSync(expected, "utf8"));
});
