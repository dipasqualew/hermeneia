import { pathToFileURL } from "node:url";
import { expect, type Browser, type Page } from "@playwright/test";

/** Reports from a replay or a comparison, in the app and after download. */
export function reports(page: Page) {
  const files = page.getByRole("region", { name: "Reports", exact: true });
  return {
    async keep(report: string) {
      const kept = page.getByRole("status", { name: "Workspace notice" });
      await files.getByRole("button", { name: `Keep ${report}`, exact: true }).click();
      await expect(kept).toHaveText(/^Kept /);
      return (await kept.innerText()).match(/^Kept (\S+)\. /)![1]!;
    },

    open: (path: string) => files.getByRole("button", { name: `Open ${path}`, exact: true }).click(),

    async expectLink(path: string, name: RegExp) {
      const frame = page.getByLabel(`Page ${path}`, { exact: true }).contentFrame();
      await expect(frame.getByRole("link", { name }).first()).toBeVisible();
    },

    async download(path: string, to: string) {
      const saving = page.waitForEvent("download");
      await files.getByRole("link", { name: path, exact: true }).click();
      await (await saving).saveAs(to);
    },
  };
}

export async function followOfflineLink(browser: Browser, path: string, name: RegExp) {
  const offline = await browser.newContext({ offline: true });
  try {
    const page = await offline.newPage();
    await page.goto(pathToFileURL(path).href);
    await page.getByRole("link", { name }).first().click();
    await expect(page).toHaveURL(/#/);
  } finally {
    await offline.close();
  }
}
