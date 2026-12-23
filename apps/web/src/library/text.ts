export type Piece = { text: string; isBold: boolean; at: number };

/** Takes `The **Disk Health Log** has it.` apart at its marks. A mark without a partner stays. */
export function splitBold(text: string): Piece[] {
  const pieces: Piece[] = [];
  let end = 0;
  for (const match of text.matchAll(/\*\*(.+?)\*\*/g)) {
    pieces.push({ text: text.slice(end, match.index), isBold: false, at: end });
    pieces.push({ text: match[1] ?? "", isBold: true, at: match.index });
    end = match.index + match[0].length;
  }
  pieces.push({ text: text.slice(end), isBold: false, at: end });
  return pieces.filter((piece) => piece.text !== "");
}
