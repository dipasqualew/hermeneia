import { Alert, Button, Link, List, ListItem, Stack, Typography } from "@mui/material";
import type { RunDetail } from "./api.ts";
import type { Reading } from "./client.ts";
import { relying, supporting } from "./inferences.ts";
import type { Item } from "./passage.ts";
import { PassageView, startOf, type Selection } from "./PassageView.tsx";
import { findModule, summarise } from "./RunView.tsx";

/** A reading of a passage, by the IDs of its runs, with what was selected in it. */
export type Shown = {
  id: string;
  reading: Reading;
  trail: Selection[];
  /** What became of the selection when it came from another reading. */
  note?: { text: string; uncertain: boolean };
};

const textOf = ({ review, texts }: Reading, name: string) => {
  const file = review.editions.find((edition) => edition.name === name)?.file;
  return file === undefined ? undefined : texts[file];
};

const placesOf = (item: Item) =>
  JSON.stringify(item.quotes.map(({ edition, words, at }) => [edition, words, at]));

/** The item with the same name and role, if it quotes the same words at the same settled places. */
export function counterpart(item: Item, { review }: Reading): Item | undefined {
  const other = review.items.find(({ id, role }) => id === item.id && role === item.role);
  const settled = item.quotes.every(({ at, state }) => at || state === "no edition");
  return other && settled && placesOf(other) === placesOf(item) ? other : undefined;
}

/** Moves the selection to another reading, as far as the editions and spans agree. */
export function carry(from: Shown, to: Shown): Shown {
  const { edition, item: id, range } = from.trail.at(-1)!;
  const item = from.reading.review.items.find((candidate) => candidate.id === id);
  const go = (selection: Selection, text: string, uncertain = false): Shown => {
    const { focus: _, ...last } = to.trail.at(-1)!;
    // The evidence that was open here stays open if the same thing is selected.
    const same = JSON.stringify(last) === JSON.stringify(selection);
    const trail = same ? to.trail : [...to.trail, selection];
    return { ...to, trail, note: { text, uncertain } };
  };

  const text = textOf(from.reading, edition);
  const isSame = text !== undefined && text === textOf(to.reading, edition);
  // `check` names no edition, so only the names and quoted lines can agree.
  const noText = !from.reading.review.editions.length && !to.reading.review.editions.length;
  if (!isSame && !noText) {
    const note = "The two readings do not share the text of this edition, so the selection was not kept.";
    return go(startOf(to.reading.review), note, true);
  }
  if (!item) return go(range ? { edition, range } : { edition }, "The same place in the same text.");
  if (counterpart(item, to.reading)) {
    return go(
      { edition, item: item.id },
      `${item.short} has the same name and words here. That does not make it the same formal question.`,
    );
  }
  const at = item.quotes.find((quote) => quote.edition === edition && quote.at)?.at;
  return go(
    at ? { edition, range: at } : { edition },
    `Alignment is uncertain: nothing here has the name ${item.short} and the same settled words.` +
      (at ? " The words themselves are selected instead." : ""),
    true,
  );
}

/** The moves of a narration that lead to or from an atom. */
function movesAt({ review }: Reading, { id }: Item): string[] {
  const { links } = review.inferences;
  return [...supporting(links, id), ...relying(links, id)].map(({ from, to, label, outcome }) =>
    [`${from.join(", ")} → ${to}: ${label}`, outcome !== `hermeneutical_${label}` && outcome]
      .filter(Boolean)
      .join(" · "),
  );
}

function nameOf({ reading }: Shown): string {
  const { entry, hermeneutic, disabledRules } = reading.runs[0]!.settings;
  const short = (path: string) => path.split("/").at(-1)!.replace(/\.hn$/, "");
  const without = disabledRules.length ? ` without ${disabledRules.join(", ")}` : "";
  return hermeneutic ? `${short(entry)} under ${short(hermeneutic)}${without}` : short(entry);
}

type Props = {
  readings: Shown[];
  shownId: string;
  /** Shows a reading in its new state. */
  onChange: (next: Shown) => void;
  changedIn: (run: RunDetail) => string[];
  onRun: (run: RunDetail) => void;
  onCompare: (ids: string[]) => void;
  onOpen: (from: RunDetail, path: string, line?: number) => void;
};

export function Passages(props: Props) {
  const { readings, shownId, onChange, changedIn, onRun, onCompare, onOpen } = props;
  const shown = readings.find(({ id }) => id === shownId);
  if (!shown) return null;
  const { reading, trail, note } = shown;
  const { runs, review } = reading;
  const first = runs[0]!;
  const outdated = [...new Set(runs.flatMap(changedIn))];
  const atom = review.items.find(({ id, role }) => id === trail.at(-1)!.item && role === "atom");

  return (
    <section>
      <Typography variant="h6" component="h2">
        Passage
      </Typography>
      {readings.length > 1 && (
        <List dense disablePadding aria-label="Readings of the passage">
          {readings.map((other) => {
            const twin = atom && textOf(other.reading, atom.quotes[0]?.edition ?? "") ===
              textOf(reading, atom.quotes[0]?.edition ?? "") && counterpart(atom, other.reading);
            return (
              <ListItem key={other.id} disableGutters sx={{ display: "block" }}>
                <Stack direction="row" spacing={1}>
                  <Button
                    size="small"
                    variant={other === shown ? "contained" : "outlined"}
                    aria-pressed={other === shown}
                    onClick={() => other !== shown && onChange(carry(shown, other))}
                  >
                    {nameOf(other)}
                  </Button>
                  {/* The reader has no page for two narrations. Their moves are below instead. */}
                  {other !== shown && first.settings.command !== "compile" && (
                    <Button
                      size="small"
                      aria-label={`Compare with ${nameOf(other)}`}
                      onClick={() => onCompare([shown.id, other.id])}
                    >
                      Compare
                    </Button>
                  )}
                  <Typography variant="caption">{other.reading.runs[0]!.id}</Typography>
                </Stack>
                {atom && !twin && (
                  <Typography variant="body2">No atom {atom.short} with the same words</Typography>
                )}
                {twin &&
                  movesAt(other.reading, twin).map((move, index) => (
                    <Typography key={index} variant="body2">
                      {move}
                    </Typography>
                  ))}
              </ListItem>
            );
          })}
        </List>
      )}
      {note && readings.length > 1 && (
        <Alert severity={note.uncertain ? "warning" : "info"}>{note.text}</Alert>
      )}
      {runs.map((from) => (
        <Typography key={from.id} variant="body2">
          <Link component="button" onClick={() => onRun(from)}>
            {from.args[0]}
          </Link>
          {from.result?.kind === "finished"
            ? summarise(from.settings.command, from.result).map(
                ([name, value]) => ` · ${name}: ${value}`,
              )
            : ` · ${from.result?.message}`}
        </Typography>
      ))}
      {outdated.length > 0 && (
        <Alert severity="warning">
          Older reading. These inputs have changed since: {outdated.join(", ")}
        </Alert>
      )}
      <PassageView
        review={review}
        trail={trail}
        // The note is about the place that was carried over, not about later ones.
        onTrail={(next) => onChange({ ...shown, trail: next, note: undefined })}
        report={reading.report}
        run={first}
        texts={reading.texts}
        fileOf={(module) => findModule(module, first)}
        onOpen={(path, line) => onOpen(first, path, line)}
      />
    </section>
  );
}
