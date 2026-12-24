import { test } from "./fixtures.ts";
import { reader } from "./pages/reader.ts";

test("imports a program with its text, compiles it and reads it", async ({ page }) => {
  const book = reader(page);
  const folder = "../fixtures/three-readings";
  await book.import([`${folder}/program.hn`, `${folder}/passage.txt`]);
  await book.compile();
  await book.expectText("Orpheus loved Eurydice. The god of the dead forbade him");
  await book.expectOnPage("He lost her again.");
  await book.select(/He lost her again/);
  await book.expectSelected("He lost her again.");
  await book.expectNote("He looked back at her before they reached daylight.");
  await book.press("ArrowRight");
  await book.expectSelected("Therefore he loved no one else.");
});

test("reads Plato as a book and follows an inference back through the text", async ({ page }) => {
  const book = reader(page);
  await book.open(/Euthydemus/);
  await book.expectTitle("Euthydemus");
  await book.expectChecked();
  await book.expectTally("Follows", 1);
  await book.expectTally("Leap", 1);
  await book.select(/ergo, he is your father/);
  await book.expectNote("This does not follow.");
  await book.expectGround("And is he not yours?");
  await book.follow("Rests on", /Then he is a father/);
  await book.expectSelected("Then he is a father, and he is yours");
  await book.expectNote("This follows from what it rests on.");
  await book.showFormal("by_a_puppy");
  await book.back();
  await book.expectSelected("ergo, he is your father");
  await book.reload();
  await book.expectText("Then you beat your father, he said.");
  await book.expectOnShelf("Euthydemus");
});
