import { Alert, Button, IconButton, LinearProgress, Link, MenuItem, TextField } from "@mui/material";
import { useEffect, useMemo, useRef, useState } from "react";
import type { Settings } from "./api.ts";
import { explain, plain, tones, wordsOf, type Book, type Connection, type Connections, type Tone } from "./book.ts";
import type { Reading } from "./client.ts";
import { evidenceFor } from "./evidence.ts";
import { EvidenceView, type Focus } from "./EvidenceView.tsx";
import { Icon } from "./Icon.tsx";
import { shorten } from "./inferences.ts";
import type { Place } from "./passage.ts";
import { findModule } from "./RunView.tsx";

type Props = {
  book: Book;
  reading: Reading;
  settings: Settings;
  checking: boolean;
  error?: string;
  /** The first and last paragraph in view. */
  view: { first: number; last: number };
  place?: { label: string; title: string };
  progress: number;
  selected?: string;
  connections?: Connections;
  canGoBack: boolean;
  onSelect: (id: string) => void;
  onStep: (by: 1 | -1, among?: string[]) => void;
  onPeek: (id?: string) => void;
  onBack: () => void;
  onClose: () => void;
  onEdition: (name: string) => void;
  onOpen: (path: string, line?: number) => void;
};

/** Beside the text: the notes on this page and the work as a whole, or one note in full. */
export function Rail(props: Props) {
  const { selected, checking, error } = props;
  const rail = useRef<HTMLElement>(null);
  useEffect(() => {
    if (rail.current) rail.current.scrollTop = 0;
  }, [selected]);
  return (
    <aside ref={rail} className={selected ? "rail open" : "rail"} aria-label="Notes">
      {checking && (
        <div className="checking" role="status">
          <LinearProgress />
          The proofs are being checked in Lean. You can read on meanwhile.
        </div>
      )}
      {error && (
        <Alert severity="warning">
          The proofs could not be checked. <pre>{error}</pre>
        </Alert>
      )}
      {selected ? <Detail key={selected} {...props} selected={selected} /> : <Overview {...props} />}
    </aside>
  );
}

const Dot = ({ tone }: { tone: Tone }) => <i className={`dot ${tone}`} aria-hidden="true" />;

/** Notes in a module set words apart with backticks. */
const quoted = (note: string) => note.replace(/`([^`]+)`/g, "“$1”");

const count = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString("en")} ${n === 1 ? one : many}`;

function Overview({ book, reading, settings, checking, view, place, progress, onSelect, onStep, onPeek, onEdition }: Props) {
  const { notes, order, paragraphs, chars, edition } = book;
  const from = paragraphs[view.first]?.start ?? 0;
  const to = paragraphs[view.last]?.end ?? 0;
  const here = order.filter((id) => notes.get(id)!.spans.some(({ start, end }) => start < to && end > from));

  const whole = useMemo(() => {
    const byTone = (tone: Tone) => order.filter((id) => notes.get(id)!.tone === tone);
    let covered = 0;
    let at = 0;
    const spans = order.flatMap((id) => notes.get(id)!.spans).sort((a, b) => a.start - b.start);
    for (const { start, end } of spans) {
      covered += Math.max(0, end - Math.max(start, at));
      at = Math.max(at, end);
    }
    return {
      words: chars.join("").split(/\s+/).filter(Boolean).length,
      covered: Math.round((100 * covered) / (paragraphs.reduce((sum, { start, end }) => sum + end - start, 0) || 1)),
      tones: (Object.keys(tones) as (keyof typeof tones)[])
        .map((tone) => ({ tone, ids: byTone(tone) }))
        .filter(({ ids }) => ids.length),
      added: [...notes.values()].filter(({ item }) => ["commitment", "assumption"].includes(item.role)).length,
      unplaced: [...notes.values()].filter(({ item, spans }) => item.quotes.length && !spans.length).length,
    };
  }, [book]);

  const texts = reading.review.editions.filter(({ file }) => file);
  const checker = { compile: "Hermeneia’s compiler", check: "Hermeneia’s Rust checker" }[settings.command as string] ?? "Lean";
  return (
    <>
      <section aria-labelledby="on-this-page">
        <h2 id="on-this-page">On this page</h2>
        {place && (
          <p className="whereabouts">
            {place.title && `${place.title} · `}
            {place.label}
          </p>
        )}
        {here.length === 0 ? (
          <p>Nothing here is annotated. Read on.</p>
        ) : (
          <ul className="here" aria-labelledby="on-this-page">
            {here.map((id) => {
              const { tone, label } = notes.get(id)!;
              return (
                <li key={id}>
                  <button
                    onClick={() => onSelect(id)}
                    onMouseEnter={() => onPeek(id)}
                    onMouseLeave={() => onPeek()}
                  >
                    <q>{wordsOf(book, id)}</q>
                    <small>
                      <Dot tone={tone} /> {label}
                    </small>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      <section aria-labelledby="whole-text">
        <h2 id="whole-text">The whole text</h2>
        <ul className="tally" aria-labelledby="whole-text">
          {whole.tones.map(({ tone, ids }) => (
            <li key={tone}>
              <button title="Go to the next one" onClick={() => onStep(1, ids)}>
                <Dot tone={tone} />
                <span>{tones[tone]}</span>
                <b>{ids.length}</b>
              </button>
            </li>
          ))}
        </ul>
        <dl>
          <dt>Read</dt>
          <dd>{Math.round(progress * 100)}%</dd>
          <dt>Length</dt>
          <dd>
            {count(whole.words, "word")}, about {count(Math.max(1, Math.round(whole.words / 230)), "minute")}
          </dd>
          <dt>Annotated</dt>
          <dd>{whole.covered}% of the text</dd>
          {whole.added > 0 && (
            <>
              <dt>Added</dt>
              <dd>{count(whole.added, "assumption")} by the interpreter</dd>
            </>
          )}
          {whole.unplaced > 0 && (
            <>
              <dt>Not placed</dt>
              <dd>{count(whole.unplaced, "quotation")}</dd>
            </>
          )}
        </dl>
      </section>

      <section aria-labelledby="about-text">
        <h2 id="about-text">About</h2>
        {texts.length > 1 && (
          <TextField
            select
            fullWidth
            size="small"
            label="Edition"
            value={edition?.name ?? ""}
            onChange={(event) => onEdition(event.target.value)}
          >
            {texts.map(({ name }) => (
              <MenuItem key={name} value={name}>
                {shorten(name)}
              </MenuItem>
            ))}
          </TextField>
        )}
        <dl>
          {edition?.translator && (
            <>
              <dt>Translator</dt>
              <dd>{edition.translator}</dd>
            </>
          )}
          {edition?.url && (
            <>
              <dt>Source</dt>
              <dd>
                <Link href={edition.url} target="_blank" rel="noreferrer">
                  {new URL(edition.url).hostname}
                </Link>
              </dd>
            </>
          )}
          {settings.command === "compile" && (
            <>
              <dt>Read as</dt>
              <dd>{settings.hermeneutic.split("/").at(-1)!.replace(/^Readings\.|\.hn$/g, "")}</dd>
            </>
          )}
          <dt>{checking ? "Checking with" : "Checked by"}</dt>
          <dd>{checker}</dd>
        </dl>
      </section>
      <p className="hint">
        Select underlined words to see what they rest on. <kbd>←</kbd> <kbd>→</kbd> go from note to note.
      </p>
    </>
  );
}

function Detail(props: Props & { selected: string }) {
  const { book, reading, selected, connections, canGoBack, onSelect, onStep, onPeek, onBack, onClose, onOpen } = props;
  const { item, tone, label, spans } = book.notes.get(selected)!;
  const { grounds, added, results } = connections!;
  const [focus, setFocus] = useState<Focus>();
  const run = reading.runs[0]!;
  const evidence = evidenceFor(reading.report, selected);
  const report = reading.report as { claims?: { claim: string; reason?: string }[] } | undefined;
  const judged = evidence?.reason ?? report?.claims?.find(({ claim }) => claim === selected)?.reason;
  const reason = explain(book.notes.get(selected)!, connections!, book.notes, judged);
  const isDefinition = ({ id }: Connection) => book.notes.get(id)?.item.role === "definition";
  const isTerm = tone === "term" || item.role === "definition";
  const uses = item.uses.filter((id) => {
    const used = book.notes.get(id);
    return used && ["primitive", "definition", "predicate", "subject"].includes(used.item.role);
  });

  const lines = (module: string, place?: Place) => {
    const path = findModule(module, run);
    const source = path === undefined ? undefined : reading.texts[path];
    if (!place || path === undefined || source === undefined) return undefined;
    return { path, line: place.line, code: source.split("\n").slice(place.line - 1, place.end_line) };
  };
  const source = lines(item.module, item.place);

  const rows = (title: string, found: Connection[], hint?: string) =>
    found.length > 0 && (
      <section>
        <h3>{title}</h3>
        {hint && <p className="hint">{hint}</p>}
        <ul className="here" aria-label={title}>
          {found.map(({ id, via, why, kind }, index) => {
            const other = book.notes.get(id);
            const words = wordsOf(book, id);
            return (
              <li key={index}>
                <button
                  disabled={!other}
                  onClick={() => onSelect(id)}
                  onMouseEnter={() => onPeek(id)}
                  onMouseLeave={() => onPeek()}
                >
                  {words ? <q>{words}</q> : <span>{plain(id)}</span>}
                  {!words && other?.item.notes[0] && <small>{quoted(other.item.notes[0])}</small>}
                  <small>
                    <Dot tone={other?.tone ?? "term"} />{" "}
                    {via ? `by “${via}”` : kind === "leap" ? "no rule connects them" : (other?.label ?? plain(id))}
                  </small>
                  {/* The reason for the only step stands at the top already. */}
                  {why && why !== reason && <small>{why}</small>}
                </button>
              </li>
            );
          })}
        </ul>
      </section>
    );

  const chips = (ids: string[]) =>
    ids.map((id) => (
      <button key={id} className="chip" title={id} onClick={() => onSelect(id)}>
        {book.notes.has(id) ? plain(id) : shorten(id)}
      </button>
    ));

  return (
    <article aria-label={plain(selected)}>
      <div className="steps">
        {canGoBack && (
          <Button size="small" startIcon={<Icon name="back" />} onClick={onBack}>
            Back
          </Button>
        )}
        <span />
        <Button size="small" onClick={() => onStep(-1)}>
          Previous
        </Button>
        <Button size="small" onClick={() => onStep(1)}>
          Next
        </Button>
        <IconButton size="small" aria-label="Close the note" onClick={onClose}>
          <Icon name="close" />
        </IconButton>
      </div>
      <p className={`verdict ${tone}`}>
        <Dot tone={tone} /> {label}
      </p>
      <blockquote>{wordsOf(book, selected) || plain(selected)}</blockquote>
      {reason && <p>{reason}</p>}
      {item.notes.map((note) => (
        <p key={note} className="editorial">
          {quoted(note)}
        </p>
      ))}
      {item.uncertainties.map((doubt) => (
        <p key={doubt} className="editorial">
          Uncertain {doubt}
        </p>
      ))}
      {item.defects.map((defect) => (
        <Alert key={defect} severity="warning">
          {defect}
        </Alert>
      ))}
      {!spans.length && <p className="hint">The text does not say this in so many words.</p>}

      {rows(item.role === "atom" ? "Before it" : "Rests on", grounds)}
      {rows("The proof also needs", added.filter((one) => !isDefinition(one)), "The file does not list these among its grounds.")}
      {rows("Definitions used", added.filter(isDefinition))}
      {rows(isTerm ? "Used in" : item.role === "atom" ? "After it" : "Leads to", results)}

      {(source || evidence || uses.length > 0) && (
        <details>
          <summary>In formal terms</summary>
          {source && (
            <>
              <pre>{source.code.join("\n")}</pre>
              <Link component="button" onClick={() => onOpen(source.path, source.line)}>
                Open in the workbench
              </Link>
            </>
          )}
          {uses.length > 0 && <div className="chips" role="group" aria-label="Terms">{chips(uses)}</div>}
          {evidence && (
            <EvidenceView
              evidence={evidence}
              run={run}
              focus={focus}
              onFocus={setFocus}
              links={chips}
              sourceOf={lines}
              onOpen={onOpen}
            />
          )}
        </details>
      )}
    </article>
  );
}
