import { expect, test } from "@rstest/core";
import { splitBold } from "@web/library/text";

const show = (text: string) =>
  splitBold(text)
    .map((piece) => (piece.isBold ? `<${piece.text}>` : piece.text))
    .join("|");

test("finds the bold parts of an answer", () => {
  expect(show("The **Disk Log** has it.")).toBe("The |<Disk Log>| has it.");
  expect(show("**One** and **Two**")).toBe("<One>| and |<Two>");
  expect(show("2 ** 3 is 8")).toBe("2 ** 3 is 8");
});
