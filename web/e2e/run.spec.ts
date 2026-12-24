import { expect } from "@playwright/test";
import { test } from "./fixtures.ts";

test("runs a copy of the backward glance, breaks it and repairs it", async ({ app }) => {
  await app.openCopy(/backward glance/, /loses_again/);
  await app.run();
  await app.expectCommand("hermeneia compile fixtures/backward-glance/program.hn --hermeneutic orpheus");
  const first = await app.runId();
  const report = await app.report();
  expect(report.atoms).toHaveLength(3);
  expect(report.kinds).toEqual(["narrative_consequence", "hermeneutical_leap"]);

  const good = await app.text();
  await app.edit(good.replace("Eurydice)", "Eurydice"));
  await app.run(1);
  await app.openDiagnostic();
  await app.expectSource(/program\.hn, line \d+/);

  await app.edit(good);
  await app.disableRules("return_condition");
  await app.run();
  expect((await app.report()).kinds).toEqual(["hermeneutical_leap", "hermeneutical_leap"]);

  await app.reopenRun(first);
  await app.expectCommandWithout("--disable-rule");
  expect((await app.report()).kinds).toEqual(report.kinds);
});

test("imports a file directly, reuses its result and runs an edit", async ({ app }) => {
  await app.importFile("../fixtures/backward-glance/program.hn");
  await app.expectText(/loses_again/);
  await app.run();
  await app.expectResult("3 atoms · 2 moves");
  await app.expectResult("A1 → A2");
  await app.expectResult("A2 → A3");
  const first = await app.runId();
  await app.run();
  await app.expectCache();
  expect(await app.runId()).toBe(first);
  await app.edit((await app.text()).split("A3 ")[0]!);
  await app.run();
  await app.expectResult("2 atoms · 1 move");
  expect(await app.runId()).not.toBe(first);
});

test("runs both Ethics proposition files from a single selection each", async ({ app }) => {
  test.setTimeout(340_000);
  await app.importFile("../fixtures/ethics/Ethics.I.Propositions.hn");
  await app.expectText(/^module Ethics.I.Propositions/);
  await app.run();
  await app.expectResult("Ethics.I.Propositions.P1");
  await app.expectResult("hermeneutical leap");

  await app.importFile("../fixtures/ethics-lean/Ethics.I.Propositions.hn");
  await app.expectText(/^typed module Ethics.I.Propositions/);
  await app.run(0, 310_000);
  await app.expectResult("Ethics.I.Propositions.P1");
  await app.expectResult("9 outcomes in this file");
  await app.expectResult("verified");
  await app.expectCommand("verify fixtures/ethics-lean/PartOne.hn -I library");
  await app.edit((await app.text()).replace("claim P1:", "invalid P1:"));
  await app.run(1);
  await app.expectResult("Ethics.I.Propositions.hn:7");
});
