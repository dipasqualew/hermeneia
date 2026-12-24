import { expect, test } from "@playwright/test";

test("runs a copy of the backward glance, breaks it and repairs it", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: /backward glance/ }).click();
  await page.getByRole("button", { name: "Open a copy" }).click();
  const text = page.getByLabel("File text");
  await expect(text).toHaveValue(/loses_again/);

  const run = page.getByRole("button", { name: "Run", exact: true });
  const alert = page.getByRole("region", { name: "Run", exact: true }).getByRole("alert");
  await run.click();
  await expect(alert).toContainText("Exit code 0");
  await expect(page.getByRole("region", { name: "Command" })).toContainText(
    "hermeneia compile fixtures/backward-glance/program.hn --hermeneutic orpheus",
  );
  const stdout = page.getByRole("region", { name: "stdout" }).locator("pre");
  const kinds = async () =>
    JSON.parse((await stdout.textContent())!).relationships.map(
      ({ kind }: { kind: string }) => kind,
    );
  expect(JSON.parse((await stdout.textContent())!).atoms).toHaveLength(3);
  expect(await kinds()).toEqual(["narrative_consequence", "hermeneutical_leap"]);

  // A syntax error opens at its line, and the repaired file runs again.
  const good = await text.inputValue();
  await text.fill(good.replace("Eurydice)", "Eurydice"));
  await run.click();
  await expect(alert).toContainText("Exit code 1");
  await page.getByRole("list", { name: "Diagnostics" }).getByRole("button").first().click();
  await expect(page.getByRole("heading", { name: /program\.hn, line \d+/ })).toBeVisible();
  await text.fill(good);
  await page.getByLabel("Disabled rules").fill("return_condition");
  await run.click();
  await expect(alert).toContainText("Exit code 0");
  expect(await kinds()).toEqual(["hermeneutical_leap", "hermeneutical_leap"]);

  // The first result can still be opened.
  const runs = page.getByRole("list", { name: "Runs" }).getByRole("button");
  await expect(runs).toHaveCount(3);
  await runs.last().click();
  await expect(page.getByRole("region", { name: "Command" })).not.toContainText("--disable-rule");
  expect(await kinds()).toEqual(["narrative_consequence", "hermeneutical_leap"]);
});
