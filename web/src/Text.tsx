import { Fragment, memo } from "react";
import type { Book, Piece } from "./book.ts";

type Props = {
  book: Book;
  index: number;
  /** What each piece is to the selected note, separated by commas. */
  roles: string;
};

const spoken: Record<string, string> = {
  selected: "Selected",
  ground: "Rests on this",
  result: "Leads here",
};

/** One paragraph. It is drawn again only when its own marks change. */
export const Paragraph = memo(function Paragraph({ book, index, roles }: Props) {
  const { chars, notes } = book;
  const { label, heading } = book.paragraphs[index]!;
  // A term quoted inside a claim cuts its words in two. They are still one thing to select.
  const runs: { id?: string; role: string; pieces: Piece[] }[] = [];
  const each = roles.split(",");
  book.pieces[index]!.forEach((piece, at) => {
    const role = each[at]!;
    // A term is only marked while it is selected, so that the page stays quiet.
    const id = role || notes.get(piece.notes[0]!)?.tone !== "term" ? piece.notes[0] : undefined;
    const before = runs.at(-1);
    if (before && before.id === id && before.role === role) before.pieces.push(piece);
    else runs.push({ id, role, pieces: [piece] });
  });
  const Tag = heading ? "h2" : "p";
  return (
    <Tag data-para={index} className={label && !heading ? "numbered" : undefined}>
      {label && <span className="label">{label}</span>}
      {runs.map(({ id, role, pieces }) => {
        const words = pieces.map(({ start, end }) => (
          <span key={start} data-start={start}>
            {chars.slice(start, end).join("")}
          </span>
        ));
        const [first, last] = [pieces[0]!, pieces.at(-1)!];
        if (id === undefined) return <Fragment key={first.start}>{words}</Fragment>;
        const { tone, label } = notes.get(id)!;
        const relation = spoken[role.split(" ")[0]!];
        return (
          <span
            key={first.start}
            data-note={id}
            className={`mark ${tone} ${role}`}
            role="button"
            tabIndex={0}
            aria-label={`${relation ?? label}: ${chars.slice(first.start, last.end).join("").trim()}`}
            onKeyDown={(event) => {
              if (event.key !== "Enter" && event.key !== " ") return;
              event.preventDefault();
              event.currentTarget.click();
            }}
          >
            {words}
          </span>
        );
      })}
    </Tag>
  );
});
