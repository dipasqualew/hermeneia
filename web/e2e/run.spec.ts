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
