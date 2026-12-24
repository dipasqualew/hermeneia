import { test } from "./fixtures.ts";

test("follows both warrants on the climb and disables one warrant for a packet and run", async ({ app }) => {
  await app.openCopy(/The climb/, /stops_hearing/);
  const review = await app.readPassage();

  await test.step("Follow the grounds of A4 and return", async () => {
    await review.selectSentence(/^He looked back/);
    await review.openCard("A4");
    await review.expectList("Grounds and evidence", "fear_of_loss");
    await review.expectList("Grounds and evidence", "need_to_see");
    await review.expectLink(/fear_of_loss/, /could no longer hear/);
    await review.followGround("fear_of_loss", "A3");
    await review.expectSelected(/could no longer hear/);
    await review.expectList("Where it is used", "need_to_see");
    await review.inspectPair(/^A1/);
    await review.expectList("Pair", "A1 → A3: unassessed");
    await review.openItem("Back");
    await review.expectSelected(/He looked back/);
  });

  await test.step("Carry the changed reading into the packet and command", async () => {
    const { translation } = app;
    await translation.listReadings("fixtures/three-readings");
    await translation.expectReadings([/^orpheus/, /^cause/, /^motive/, /^symbol/]);
    await translation.expectWarning("Limits.JointPremises.hn");
    await translation.chooseReading(/^motive/, "need_to_see");
    const args = "--hermeneutic fixtures/three-readings/Readings.Motive.hn --disable-rule need_to_see";
    await translation.makePacket();
    await translation.expectPacket(args, "hermeneutic motive 1");
    await app.run();
    await app.expectCommand(args);
  });
});
