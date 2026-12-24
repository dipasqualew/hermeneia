import { test } from "./fixtures.ts";

test("reads Plato’s two clauses and follows each outcome to Lean and back", async ({ app }) => {
  await app.openCopy(/he is your father/, /YourFather/);
  const review = await app.readPassage();
  const sentence = /^Then he is a father/;
  const disputed = "ergo, he is your father";
  const ownership = ["You say that you have a dog.", "And is he not yours?", "To be sure he is."];

  await test.step("Follow the intermediate claim to its proof", async () => {
    await review.selectSentence(sentence);
    await review.expectItem("a_father_and_yours");
    await review.expectSelection("“, and the puppies are your brothers.”");
    await review.openCard("a_father_and_yours");
    await review.expectEvidence("Evidence · verified");
    await review.inspectEvidence(/^step both:/);
    await review.expectEvidence("Applies andIntro");
    await review.expectInputs([/^step a_father:/, /^step yours:/]);
    await review.expectInspected([
      ownership[0]!,
      "And he has puppies?",
      "Yes, and they are very like himself.",
      "And the dog is the father of them?",
      "Yes, he said, I certainly saw him and the mother of the puppies come together.",
      ...ownership.slice(1),
    ]);
    await review.showLean(/^Show 1-YourFather.*by_a_puppy\.lean/, "andIntro");
    await review.inspectLine(19);
    await review.expectInspected("Then he is a father, and he is yours");
  });

  await test.step("Inspect the disputed claim and its countermodel", async () => {
    await review.selectSentence(sentence);
    await review.openCard("your_father");
    await review.expectSelected(disputed);
    await review.expectSelection("FatherOf(the_dog, ctesippus)");
    await review.expectSelection("The disputed step.");
    await review.openItem("FatherOf");
    await review.expectSelection("primitive FatherOf(father: Creature, child: Creature)");
    await review.openItem("Back");
    await review.expectSelected(disputed);
    await review.expectEvidence("Evidence · unwarranted_in_scope");
    await review.expectList("Facts", "fact Owns(owner, dog)");
    await review.inspectEvidence(/^fact FatherOf\(man, owner\)/);
    await review.showLean(/^Show 2-YourFather.*an_ordinary_household\.lean/, '["man", "owner"]');
    await review.inspectLine(21);
    await review.expectInspected(disputed);
  });

  await test.step("Open the premise, then select only the disputed words", async () => {
    await review.followUse("dog_is_yours");
    await review.expectSelected(ownership);
    await review.openItem(/Euthydemus\.Dog\.hn:14/);
    await app.expectSource(/Euthydemus\.Dog\.hn, line 14/);
    await review.expectSelected(ownership);
    await review.selectWords(/ergo, he is your father$/);
    await review.expectSelected(disputed);
    await review.expectItem("your_father");
    await review.expectNoItem("a_father_and_yours");
    await review.showFormulas();
    await review.expectPassage("claim your_father: FatherOf(the_dog, ctesippus)");
  });

  await test.step("Go from the clause to its premise, into Lean and back by keyboard", async () => {
    await review.pressOn(sentence);
    await review.pressOn("a_father_and_yours");
    await review.expectEvidence("Evidence · verified");
    await review.pressOn("dog_is_yours", "Grounds available");
    await review.expectSelected(ownership);
    await review.pressOn("a_father_and_yours", "Where it is used");
    await review.pressOn(/^step yours:/, "Lean");
    await review.pressOn(/^Show 1-YourFather.*by_a_puppy\.lean/, "Lean");
    await review.pressOn("Lean line 19", "Lean");
    await review.expectInspected("Then he is a father, and he is yours");
    for (let back = 0; back < 5; back++) await review.pressOn("Back");
    await review.expectSelection("“, and the puppies are your brothers.”");
  });

  await test.step("Look up both senses of the possessive and open their uses", async () => {
    const { translation } = app;
    await translation.lookUp("possessive", ["library", "fixtures/euthydemus"]);
    await translation.openUse("Std.Kinship.FatherOf", "Euthydemus.Dog.your_father");
    await app.expectSource(/Euthydemus\.Dog\.hn, line 25/);
    await translation.openUse("Std.Ownership.Owns", "Euthydemus.Dog.dog_is_yours");
    await app.expectSource(/Euthydemus\.Dog\.hn, line 14/);
  });
});
