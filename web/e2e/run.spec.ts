import { expect, test } from "@playwright/test";

test("runs the backward glance through the real binary", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Example").click();
  await page.getByRole("option", { name: /backward glance/ }).click();
  await expect(page.getByRole("region", { name: "Command" })).toContainText(
    "hermeneia compile fixtures/backward-glance/program.hn --hermeneutic orpheus",
  );
  await page.getByRole("button", { name: "Run" }).click();
  await expect(page.getByRole("alert")).toContainText("Exit code 0");

  const stdout = await page.getByRole("region", { name: "stdout" }).locator("pre").textContent();
  const report = JSON.parse(stdout!);
  expect(report.atoms).toHaveLength(3);
  expect(report.relationships.map(({ kind }: { kind: string }) => kind)).toEqual([
    "narrative_consequence",
    "hermeneutical_leap",
  ]);
});
