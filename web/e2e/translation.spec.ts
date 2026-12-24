import { join } from "node:path";
import { test } from "./fixtures.ts";

test("imports the first attempt at Epictetus and verifies a reviewed copy", async ({ app }) => {
  const { translation } = app;
  await app.openCopy(/Epictetus/, /typed module Encheiridion5.WithSocrates/);
  await translation.makePacket({ typed: true });
  await translation.expectPacket("--typed --hermeneutic classical -I library", "Std.Kinship");
  await translation.savePacket("translations/first/packet.md");

  const reply = join(import.meta.dirname, "../../fixtures/typed-translations/encheiridion/raw_response.txt");
  const file = "Encheiridion5.WithSocrates.hn";
  await translation.importReply(reply);
  await translation.chooseCheck(`check-sources original/${file}`);
  await app.run();
  await app.expectResult("Source fidelity: passed");

  await translation.openReview(file);
  await app.expectText(/typed module Encheiridion5.WithSocrates/);
  const original = await app.text();
  await app.edit(`${original}\n# Reviewed\n`);
  await translation.chooseCheck(`verify reviewed/${file}`);
  await app.run();
  await app.expectResult("1 verified");

  await app.openFile(`translations/first/original/${file}`);
  await app.expectReadOnly();
  await app.expectText(original);
});
