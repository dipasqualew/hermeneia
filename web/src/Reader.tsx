import { Alert, Button, IconButton, LinearProgress } from "@mui/material";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { Settings } from "./api.ts";
import { connect, contentsOf, makeBook, placeAt, type Book } from "./book.ts";
import { readPassage, type Reading } from "./client.ts";
import { Icon } from "./Icon.tsx";
import { Masthead } from "./Masthead.tsx";
import { Margin, type Ends } from "./Margin.tsx";
import { Rail } from "./Rail.tsx";
import * as shelf from "./shelf.ts";
import { Paragraph } from "./Text.tsx";

type Props = {
  entry: string;
  settings: Settings;
  /** Nothing is known about how to read this file. */
  onUnknown: () => void;
  /** Opens a file of the reading in the workbench. */
  onOpen: (settings: Settings, path: string, line?: number) => void;
};

/** Why there is nothing to read, in the words of the compiler. */
function fault({ runs, report }: Reading): string | undefined {
  const { result } = runs[0]!;
  if (result?.kind !== "finished") return result?.message ?? "The run did not finish.";
  const status = String((report as { status?: string })?.status ?? "");
  if (report && !status.endsWith("error")) return undefined;
  return result.stderr.trim() || `Hermeneia stopped with exit code ${result.exitCode}.`;
}

const sizes = [17, 19, 21, 24];
const kept = (key: string, fallback: number) => {
  const value = Number(localStorage.getItem(`hermeneia.${key}`) ?? fallback);
  return Number.isInteger(value) ? value : fallback;
};

const calm = () => window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

export function Reader({ entry, settings, onUnknown, onOpen }: Props) {
  const [reading, setReading] = useState<Reading>();
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState<string>();
  const [edition, setEdition] = useState<string>();
  const [trail, setTrail] = useState<{ id: string; from: number }[]>([]);
  const [peek, setPeek] = useState<string>();
  const [view, setView] = useState({ first: 0, last: 0 });
  const [size, setSize] = useState(() => Math.min(Math.max(kept("size", 1), 0), sizes.length - 1));
  const [marks, setMarks] = useState(() => kept("marks", 1) === 1);
  const [rail, setRail] = useState(() => window.innerWidth > 1000);
  const [contents, setContents] = useState(false);
  const page = useRef<HTMLElement>(null);

  useEffect(() => {
    if (!settings.entry) return onUnknown();
    let current = true;
    void (async () => {
      try {
        // Lean can take minutes. The words and what they cite are there at once.
        const slow = settings.command === "verify";
        const draft = await readPassage(slow ? { ...settings, command: "resolve" } : settings);
        if (!current) return;
        const problem = fault(draft);
        if (problem) return setError(problem);
        setChecking(slow);
        setReading(draft);
        if (!slow) return;
        const judged = await readPassage(settings);
        if (!current) return;
        const failure = fault(judged);
        if (failure) setError(failure);
        else setReading(judged);
      } catch (cause) {
        if (current) setError((cause as Error).message);
      } finally {
        if (current) setChecking(false);
      }
    })();
    return () => void (current = false);
  }, []);

  const book = useMemo(
    () => reading && makeBook(reading, checking, edition),
    [reading, checking, edition],
  );
  const links = reading?.review.inferences.links ?? [];
  const selected = book?.notes.has(trail.at(-1)?.id ?? "") ? trail.at(-1)!.id : undefined;
  const connections = useMemo(
    () => (selected ? connect(links, selected) : undefined),
    [links, selected],
  );
  const places = useMemo(() => (book ? contentsOf(book) : []), [book]);

  const volume = shelf.find(entry);
  const title = book?.edition?.work ?? volume?.title ?? entry.split("/").at(-1)!;

  const scrollTo = (element: Element | null | undefined, block: ScrollLogicalPosition, instant = false) =>
    element?.scrollIntoView?.({ block, behavior: instant || calm() ? "instant" : "smooth" });
  const paragraphAt = (index: number) => page.current?.querySelector(`[data-para="${index}"]`);

  /** Brings the words of a note into view, unless they are there already. */
  const show = (book: Book, id: string) => {
    const start = book.notes.get(id)?.spans[0]?.start;
    const element = page.current?.querySelector(`[data-start="${start}"]`);
    if (!element) return;
    const { top, bottom } = element.getBoundingClientRect();
    if (top < 80 || bottom > window.innerHeight * (window.innerWidth > 1000 ? 0.9 : 0.4)) {
      scrollTo(element, window.innerWidth > 1000 ? "center" : "start");
    }
  };

  const select = useCallback(
    (id: string) => {
      setPeek(undefined);
      setTrail((trail) =>
        trail.at(-1)?.id === id ? trail : [...trail, { id, from: window.scrollY }],
      );
      if (book) show(book, id);
    },
    [book],
  );
  const close = () => setTrail([]);
  const back = () => {
    const from = trail.at(-1)?.from;
    setTrail(trail.slice(0, -1));
    if (from !== undefined) window.scrollTo?.({ top: from, behavior: calm() ? "instant" : "smooth" });
  };

  /** Goes to the next marked words, from the selected ones or from the page in view. */
  const step = (by: 1 | -1, among = book?.order ?? []) => {
    if (!book || !among.length) return;
    const startOf = (id: string) => book.notes.get(id)!.spans[0]!.start;
    let at = selected ? among.indexOf(selected) : -1;
    if (at >= 0) at += by;
    else {
      const here = selected && book.notes.get(selected)!.spans[0]
        ? startOf(selected)
        : (book.paragraphs[view.first]?.start ?? 0);
      const next = among.findIndex((id) => startOf(id) >= here);
      at = by > 0 ? (next < 0 ? 0 : next) : (next < 0 ? among.length : next) - 1;
    }
    const id = among[(at + among.length) % among.length]!;
    select(id);
  };

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
      if ((event.target as Element).closest?.("input, textarea, [role=listbox], [role=combobox]")) return;
      if (event.key === "Escape") {
        if (contents) setContents(false);
        else close();
      } else if (event.key === "ArrowRight") step(1);
      else if (event.key === "ArrowLeft") step(-1);
      else return;
      event.preventDefault();
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  });

  // Open where the reader left off.
  const ready = !!book;
  useLayoutEffect(() => {
    if (ready && volume?.paragraph) scrollTo(paragraphAt(volume.paragraph), "start", true);
  }, [ready]);

  // Which paragraphs are in view, below the bar at the top.
  useEffect(() => {
    if (!ready || !page.current || typeof IntersectionObserver === "undefined") return;
    const visible = new Set<number>();
    const observer = new IntersectionObserver(
      (entries) => {
        for (const { target, isIntersecting } of entries) {
          const index = Number(target.getAttribute("data-para"));
          if (isIntersecting) visible.add(index);
          else visible.delete(index);
        }
        if (visible.size) setView({ first: Math.min(...visible), last: Math.max(...visible) });
      },
      { rootMargin: "-72px 0px -8% 0px" },
    );
    page.current.querySelectorAll("[data-para]").forEach((element) => observer.observe(element));
    return () => observer.disconnect();
  }, [ready, book?.edition?.name]);

  const progress = book ? (book.paragraphs[view.last]?.end ?? 0) / (book.chars.length || 1) : 0;
  useEffect(() => {
    if (!ready || !volume) return;
    const timer = setTimeout(
      () => shelf.put({ ...volume, title, paragraph: view.first, progress }),
      400,
    );
    return () => clearTimeout(timer);
  }, [ready, view, title]);

  useEffect(() => {
    localStorage.setItem("hermeneia.size", String(size));
    localStorage.setItem("hermeneia.marks", marks ? "1" : "0");
  }, [size, marks]);

  /** What each marked piece is to the selection, as one string per paragraph. */
  const roles = useMemo(() => {
    if (!book) return [];
    const has = (list: { id: string }[] | undefined, notes: string[]) =>
      list?.some(({ id }) => notes.includes(id));
    return book.pieces.map((pieces) =>
      pieces
        .map(({ notes }) =>
          selected && notes.includes(selected)
            ? "selected"
            : has(connections?.grounds, notes) || has(connections?.added, notes)
              ? "ground"
              : has(connections?.results, notes)
                ? "result"
                : "",
        )
        .map((role, index) => (peek && pieces[index]!.notes.includes(peek) ? `${role} peek` : role))
        .join(","),
    );
  }, [book, selected, connections, peek]);

  const ends = useMemo<Ends | undefined>(() => {
    if (!book || !selected) return undefined;
    const spans = (id: string) => book.notes.get(id)?.spans.map(({ start }) => start) ?? [];
    const all = (list: { id: string }[]) => list.map(({ id }) => spans(id)).filter((found) => found.length);
    return {
      from: spans(selected),
      grounds: all([...connections!.grounds, ...connections!.added]),
      results: all(connections!.results),
    };
  }, [book, selected, connections]);

  if (!book || !reading) {
    return (
      <div className="paper">
        <Masthead title={title} />
        <main className="cover">
          <h1>{title}</h1>
          {volume?.author && <p className="author">{volume.author}</p>}
          {error ? (
            <>
              <Alert severity="error">
                This could not be compiled.
                <pre>{error}</pre>
              </Alert>
              <Button
                variant="contained"
                onClick={() => {
                  const [, line] = /:(\d+):\d+: /.exec(error) ?? [];
                  onOpen(settings, entry, line && error.startsWith(entry) ? Number(line) : undefined);
                }}
              >
                Mend it in the workbench
              </Button>
            </>
          ) : (
            <>
              <LinearProgress aria-label="Compiling" />
              <small>Compiling…</small>
            </>
          )}
        </main>
      </div>
    );
  }

  const place = placeAt(book, view.first);
  return (
    <div className={`paper reading${rail ? " with-rail" : ""}`}>
      <Masthead
        title={
          <>
            <strong>{title}</strong>
            {place && <span>{place.title || place.label}</span>}
          </>
        }
      >
        {places.length > 1 && (
          <IconButton aria-label="Contents" title="Contents" aria-expanded={contents} onClick={() => setContents(!contents)}>
            <Icon name="contents" />
          </IconButton>
        )}
        <IconButton className="letter small" aria-label="Smaller text" title="Smaller text" disabled={size === 0} onClick={() => setSize(size - 1)}>
          A
        </IconButton>
        <IconButton className="letter" aria-label="Larger text" title="Larger text" disabled={size === sizes.length - 1} onClick={() => setSize(size + 1)}>
          A
        </IconButton>
        <IconButton aria-label="Mark the words" title="Mark the words" aria-pressed={marks} onClick={() => setMarks(!marks)}>
          <Icon name="marks" />
        </IconButton>
        <IconButton aria-label="Notes" title="Notes" aria-pressed={rail} onClick={() => setRail(!rail)}>
          <Icon name="notes" />
        </IconButton>
      </Masthead>
      <div className="progress" style={{ transform: `scaleX(${progress})` }} aria-hidden="true" />

      {contents && (
        <>
          <div className="veil" onClick={() => setContents(false)} />
          <nav className="contents" aria-label="Contents">
            <ol>
              {places.map(({ index, label, title, words }) => (
                <li key={index}>
                  <button
                    onClick={() => {
                      setContents(false);
                      close();
                      scrollTo(paragraphAt(index), "start", true);
                    }}
                  >
                    <strong>{title || label}</strong> <span>{words}</span>
                  </button>
                </li>
              ))}
            </ol>
          </nav>
        </>
      )}

      <div className="spread">
        <main
          className={`leaf${marks ? "" : " unmarked"}${selected ? " has-selection" : ""}`}
          style={{ fontSize: sizes[size] }}
          onClick={(event) => {
            // Selecting words to copy them is not a click on a note.
            if (!window.getSelection()?.isCollapsed) return;
            const note = (event.target as Element).closest("[data-note]")?.getAttribute("data-note");
            if (note) {
              select(note);
              if (!rail) setRail(true);
            } else close();
          }}
        >
          <header className="title-page">
            <h1>{title}</h1>
            <p>
              {[volume?.author, book.edition?.translator && `translated by ${book.edition.translator}`]
                .filter(Boolean)
                .join(", ")}
            </p>
            {book.assembled && <p className="aside">{book.assembled}</p>}
          </header>
          <article ref={page} aria-label="Text">
            <Margin page={page} ends={marks ? ends : undefined} redraw={`${size} ${rail}`} />
            {book.paragraphs.map((paragraph, index) => (
              <Paragraph key={paragraph.start} book={book} index={index} roles={roles[index]!} />
            ))}
          </article>
        </main>
        {rail && (
          <Rail
            book={book}
            reading={reading}
            settings={settings}
            checking={checking}
            error={error}
            view={view}
            place={place}
            progress={progress}
            selected={selected}
            connections={connections}
            canGoBack={trail.length > 1}
            onSelect={select}
            onStep={step}
            onPeek={setPeek}
            onBack={back}
            onClose={close}
            onEdition={(name) => {
              close();
              setEdition(name);
            }}
            onOpen={(path, line) => onOpen(settings, path, line)}
          />
        )}
      </div>
    </div>
  );
}
