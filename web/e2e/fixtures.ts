import { test as base } from "@playwright/test";
import { workspace } from "./pages/workspace.ts";

export const test = base.extend<{ app: ReturnType<typeof workspace> }>({
  app: async ({ page, baseURL }, use) => {
    // The model reply comes from a fixture. Never send browser requests to a provider.
    await page.context().route("**/*", (route) =>
      new URL(route.request().url()).origin === baseURL ? route.continue() : route.abort(),
    );
    await use(workspace(page));
  },
});
