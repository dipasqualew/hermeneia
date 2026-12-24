import { test } from "./fixtures.ts";

test("traces a waiting claim to the rejected step", async ({ app }) => {
  await app.openCopy(/Voyage/, /sought/);
  const review = await app.readPassage();
  await review.openInGroup(/^Claims \(/, "sought");
  for (const claim of ["missed", "away"]) {
    await review.expectEvidence("Evidence · unresolved");
    await review.followDependency(claim);
  }
  await review.expectEvidence("Evidence · rejected_step");
  await review.expectEvidence("rejected here");
});
