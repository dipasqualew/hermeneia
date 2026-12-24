import {
  Alert,
  Box,
  Button,
  Chip,
  Link,
  MenuItem,
  Paper,
  Stack,
  TextField,
  ToggleButton,
  ToggleButtonGroup,
  Typography,
} from "@mui/material";
import { Fragment, useMemo, useState } from "react";
import type { RunDetail } from "./api.ts";
import { evidenceFor } from "./evidence.ts";
import { EvidenceView, type Focus } from "./EvidenceView.tsx";
import { colours, InferenceList } from "./InferenceList.tsx";
import { relying, supporting, type Link as Inference } from "./inferences.ts";
import {
  cut,
  overlap,
  quoting,
  sentences,
  unquoted,
  type Item,
  type Place,
  type Quote,
  type Range,
  type Review,
} from "./passage.ts";

export type Selection = { edition: string; item?: string; range?: Range; focus?: Focus };
type Mode = "plain" | "marked" | "beside";

type Props = {
  review: Review;
  /** Every selection so far, so that going back restores the one before. */
  trail: Selection[];
  onTrail: (trail: Selection[]) => void;
  /** The report behind the review, and the run that made it. */
  report: unknown;
  run: RunDetail;
  /** The files that the two runs read. */
  texts: Record<string, string>;
  /** The file of a module, or of the entry when the name is empty. */
  fileOf: (module: string) => string | undefined;
  onOpen: (path: string, line: number) => void;
};

const additions = ["commitment", "derivation", "countermodel"];

/** Where reading starts: the first edition with a text. */
export const startOf = ({ editions }: Review): Selection => ({
  edition: (editions.find(({ file }) => file) ?? editions[0])?.name ?? "",
});

export function PassageView(props: Props) {
  const { review, trail, onTrail: setTrail, report, run, texts, fileOf, onOpen } = props;
  const { editions, items, inferences } = review;
  const [mode, setMode] = useState<Mode>("marked");
  const { edition: editionName, item: itemId, range, focus } = trail.at(-1)!;
  const select = (selection: Selection) => setTrail([...trail, selection]);

  const edition = editions.find(({ name }) => name === editionName);
  const text = edition?.file === undefined ? undefined : texts[edition.file];
  const chars = useMemo(() => [...(text ?? "")], [text]);
  const parts = useMemo(() => sentences(text ?? ""), [text]);
  const item = items.find(({ id }) => id === itemId);

  const quotesHere = (of: Item[]) =>
    of.flatMap(({ quotes }) => quotes).filter((quote) => quote.edition === editionName);
  const settled = quotesHere(items).flatMap(({ at }) => at ?? []);
  const unsettled = quotesHere(items).flatMap(({ candidates }) => candidates);
  const chosen = item ? quotesHere([item]).flatMap(({ at }) => at ?? []) : range ? [range] : [];
  const maybe = item ? quotesHere([item]).flatMap(({ candidates }) => candidates) : [];

  const evidence = item && evidenceFor(report, item.id);
  // The words behind the step, or other part of the evidence, that is being inspected.
  const attempt = evidence?.attempts.find(({ name }) => name === focus?.attempt);
  const entries = (focus?.attempt === "" ? evidence?.open : attempt)?.entries ?? [];
  const behind = entries.find(({ key }) => key === focus?.key)?.items ?? [];
  const inspected = quotesHere(items.filter(({ id }) => behind.includes(id))).flatMap(
    ({ at }) => at ?? [],
  );

  const selected = item ? [item] : range ? quoting(items, editionName, range).certain : [];
  const nameOf = (id: string) => items.find((candidate) => candidate.id === id)?.short ?? id;
  /** The words at the other end of each link, with what to write before them. */
  const ends = (side: "support" | "reliance") => {
    // By the item at the other end, then by the pair, such as `A3 → A4`.
    const labels = new Map<string, Map<string, string[]>>();
    const add = (end: string, pair: string, { kind, label, outcome }: Inference) => {
      const pairs = labels.get(end) ?? new Map<string, string[]>();
      const words = kind === "cited" && outcome ? `${label} (${outcome})` : label;
      labels.set(end, pairs.set(pair, [...(pairs.get(pair) ?? []), words]));
    };
    for (const { id, short } of mode === "plain" ? [] : selected) {
      if (side === "support") {
        for (const link of supporting(inferences.links, id)) {
          for (const ground of link.from) add(ground, `${nameOf(ground)} → ${short}`, link);
        }
      } else {
        for (const link of relying(inferences.links, id)) {
          add(link.to, `${short} → ${nameOf(link.to)}`, link);
        }
      }
    }
    return items.flatMap((end) => {
      const pairs = [...(labels.get(end.id) ?? [])];
      const spans = pairs.length ? quotesHere([end]).flatMap(({ at }) => at ?? []) : [];
      const label = pairs.map(([pair, words]) => `${pair}: ${words.join(", ")}`).join("; ");
      return spans.map((at, index) => ({ at, label: index ? "" : `[${label}]` }));
    });
  };
  const supports = ends("support");
  const reliances = ends("reliance");

  /** Stays in the edition being read if the item is quoted from it. */
  function openItem(id: string) {
    const quotes = items.find((candidate) => candidate.id === id)?.quotes ?? [];
    const elsewhere = quotes.find((quote) => editions.some(({ name }) => name === quote.edition));
    const stay = !elsewhere || quotes.some((quote) => quote.edition === editionName);
    select({ edition: stay ? editionName : elsewhere.edition, item: id });
  }

  /** The words that are selected in the page, or else the sentence that was clicked. */
  function selectWords(target: Element) {
    const selected = window.getSelection();
    if (selected && !selected.isCollapsed) {
      const { startContainer, startOffset, endContainer, endOffset } = selected.getRangeAt(0);
      const start = offsetAt(startContainer, startOffset);
      const end = offsetAt(endContainer, endOffset);
      if (start !== undefined && end !== undefined && start < end) {
        return select({ edition: editionName, range: { start, end } });
      }
    }
    const sentence = target.closest("[data-sentence]")?.getAttribute("data-sentence");
    if (sentence) select({ edition: editionName, range: parts[Number(sentence)] });
  }

  const inAny = (piece: Range, ranges: Range[]) => ranges.some((other) => overlap(piece, other));

  const sentence = (part: Range, index: number) => (
    <span
      role="button"
      aria-label={chars.slice(part.start, part.end).join("")}
      tabIndex={0}
      data-sentence={index}
      style={{ cursor: "pointer" }}
      onKeyDown={(event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        select({ edition: editionName, range: part });
      }}
    >
      {cut(part, [...settled, ...unsettled, ...chosen]).map((piece) => {
        const isChosen = inAny(piece, chosen);
        const isMaybe = inAny(piece, maybe) || (mode !== "plain" && inAny(piece, unsettled));
        const isInspected = inAny(piece, inspected);
        const isSupport = inAny(piece, supports.map(({ at }) => at));
        const isReliance = inAny(piece, reliances.map(({ at }) => at));
        const label = [...supports, ...reliances]
          .filter(({ at, label }) => label && at.start === piece.start)
          .map(({ label }) => label)
          .join(" ");
        const isMarked = mode !== "plain" && inAny(piece, settled);
        const words = chars.slice(piece.start, piece.end).join("");
        const annotation = [isChosen && "Selected", isInspected && "Inspected", label]
          .filter(Boolean)
          .join(", ");
        return (
          <Box
            component={isChosen ? "mark" : "span"}
            key={piece.start}
            data-start={piece.start}
            data-link={label || undefined}
            role={annotation || isMarked ? "group" : undefined}
            aria-label={annotation ? `${annotation}: ${words}` : isMarked ? words : undefined}
            sx={{
              color: "inherit",
              bgcolor: isChosen
                ? "#ffe082"
                : isSupport
                  ? colours.support
                  : isReliance
                    ? colours.reliance
                    : isMarked
                      ? "#e3f2fd"
                      : "transparent",
              outline: isInspected ? "2px solid #ef6c00" : "none",
              borderBottom: isMaybe ? "2px dashed #ed6c02" : "none",
              // Generated content is no part of the passage, so offsets and selections skip it.
              "&[data-link]::before": {
                content: 'attr(data-link) " "',
                fontSize: 11,
                color: "text.secondary",
              },
            }}
          >
            {words}
          </Box>
        );
      })}
    </span>
  );

  const links = (ids: string[]) =>
    ids.map((id) => (
      <Chip
        key={id}
        size="small"
        title={id}
        label={nameOf(id)}
        onClick={() => openItem(id)}
      />
    ));

  /** The declaration as it stands in its file. */
  function lines({ module, place }: { module: string; place?: Place }) {
    const path = fileOf(module);
    const source = path === undefined ? undefined : texts[path];
    if (!place || path === undefined || source === undefined) return undefined;
    return { path, line: place.line, code: source.split("\n").slice(place.line - 1, place.end_line) };
  }

  const card = (shown: Item, quote?: Quote, brief = false) => (
    <Box component="article" aria-label={shown.short} key={shown.id} sx={{ mb: 1 }}>
      <Link component="button" sx={{ textAlign: "left" }} onClick={() => openItem(shown.id)}>
        {shown.short}
      </Link>{" "}
      <Typography variant="caption">
        {shown.role}
        {quote?.locator && ` · ${quote.locator}`}
        {quote && quote.state !== "explicit span" && ` · ${quote.state}`}
        {shown.outcome && ` · ${shown.outcome}`}
      </Typography>
      <Box component="code" sx={{ display: "block", fontSize: 13, overflowWrap: "anywhere" }}>
        {lines(shown)?.code[0]}
      </Box>
      {!brief && (
        <>
          <Remarks item={shown} />
          <Stack direction="row" spacing={0.5} useFlexGap sx={{ flexWrap: "wrap" }}>
            {links(shown.uses)}
          </Stack>
        </>
      )}
    </Box>
  );

  const seen = new Set<string>();
  /** The items that quote a sentence, in the order of their words. Notes come once. */
  const beside = (part: Range) =>
    quoting(items, editionName, part)
      .certain.map((found) => ({
        found,
        quote: found.quotes.find(
          ({ edition, at }) => edition === editionName && at && overlap(at, part),
        )!,
      }))
      .sort((a, b) => a.quote.at!.start - b.quote.at!.start)
      .map(({ found, quote }) => {
        const again = seen.has(found.id);
        seen.add(found.id);
        return card(found, quote, again);
      });

  const group = (title: string, members: Item[]) =>
    members.length > 0 && (
      <details>
        <summary role="button">
          {title} ({members.length})
        </summary>
        <Box sx={{ pl: 2, pt: 1 }}>{members.map((member) => card(member, member.quotes[0]))}</Box>
      </details>
    );

  const found = range && quoting(items, editionName, range);
  const omitted = range ? unquoted(chars, items, editionName, range) : [];
  const source = item && lines(item);

  return (
    <Stack spacing={2} component="section" aria-label="Passage review">
      <Stack direction="row" spacing={2} sx={{ alignItems: "center" }}>
        {editions.length > 1 && (
          <TextField
            select
            size="small"
            label="Edition"
            value={editionName}
            onChange={(event) => select({ edition: event.target.value })}
          >
            {editions.map(({ name }) => (
              <MenuItem key={name} value={name}>
                {name}
              </MenuItem>
            ))}
          </TextField>
        )}
        <ToggleButtonGroup
          exclusive
          size="small"
          aria-label="Annotations"
          value={mode}
          onChange={(_, value: Mode | null) => value && setMode(value)}
        >
          <ToggleButton value="plain">Words only</ToggleButton>
          <ToggleButton value="marked">Annotations</ToggleButton>
          <ToggleButton value="beside">With formulas</ToggleButton>
        </ToggleButtonGroup>
      </Stack>
      {edition && (
        <Typography variant="body2">
          <strong>{edition.name}</strong>
          {edition.attribution.map((line) => ` · ${line}`)}
          {edition.url && (
            <>
              {" · "}
              <Link href={edition.url} target="_blank" rel="noreferrer">
                {edition.url}
              </Link>
            </>
          )}
        </Typography>
      )}
      {text === undefined ? (
        <Alert severity="info">
          {edition
            ? `The text of this edition is ${edition.status.replace("_", " ")}. Choose its file under check-sources or check-translation.`
            : "These modules name no edition, so there is no passage to show."}
        </Alert>
      ) : (
        <Paper
          variant="outlined"
          role="group"
          aria-label="Passage"
          sx={{ p: 2, maxHeight: 560, overflow: "auto", whiteSpace: "pre-wrap", lineHeight: 1.8 }}
          onClick={(event) => {
            const target = event.target as Element;
            if (!target.closest("[data-beside]")) selectWords(target);
          }}
        >
          {parts.map((part, index) =>
            mode === "beside" ? (
              <Box
                key={part.start}
                sx={{ display: "grid", gridTemplateColumns: "1fr 1fr", columnGap: 3 }}
              >
                <div>{sentence(part, index)}</div>
                <Box data-beside sx={{ whiteSpace: "normal", lineHeight: 1.4 }}>
                  {beside(part)}
                </Box>
              </Box>
            ) : (
              <Fragment key={part.start}>{sentence(part, index)}</Fragment>
            ),
          )}
        </Paper>
      )}

      <Paper variant="outlined" component="section" aria-label="Selection" sx={{ p: 2 }}>
        {trail.length > 1 && (
          <Button size="small" onClick={() => setTrail(trail.slice(0, -1))}>
            Back
          </Button>
        )}
        {!range && !item && <Typography>Click a sentence, or select some words.</Typography>}
        {range && found && (
          <>
            <Typography sx={{ fontStyle: "italic", mb: 1 }}>
              {chars.slice(range.start, range.end).join("").trim()}
            </Typography>
            {found.certain.map((one) => card(one))}
            {found.possible.length > 0 && (
              <Typography variant="subtitle2">
                Might quote these words, but its place is not settled
              </Typography>
            )}
            {found.possible.map((one) => card(one))}
            {omitted.length > 0 && (
              <>
                <Typography variant="subtitle2">Quoted by nothing</Typography>
                {omitted.map((words, index) => (
                  <Typography key={index}>“{words}”</Typography>
                ))}
              </>
            )}
          </>
        )}
        {item && (
          <Stack spacing={1}>
            <Typography variant="h6" component="h3">
              {item.short}
            </Typography>
            <Typography variant="body2">
              {item.role} · {item.id}
              {item.outcome && ` · ${item.outcome}`}
            </Typography>
            {item.quotes.map((quote, index) => (
              <Typography key={index} variant="body2">
                “{quote.words}” {quote.locator && `${quote.locator} · `}
                {quote.state}
                {quote.at && ` ${quote.at.start}..${quote.at.end}`}
                {quote.candidates.length > 0 &&
                  `, found at ${quote.candidates.map(({ start, end }) => `${start}..${end}`).join(", ")}`}
                {quote.edition && quote.edition !== editionName && (
                  <>
                    {" · "}
                    <Link
                      component="button"
                      onClick={() => select({ edition: quote.edition, item: item.id })}
                    >
                      show in {quote.edition}
                    </Link>
                  </>
                )}
              </Typography>
            ))}
            {item.quotes.length === 0 && (
              <Typography variant="body2">It has no source words.</Typography>
            )}
            <Remarks item={item} />
            <InferenceList
              key={item.id}
              item={item}
              items={items}
              inferences={inferences}
              links={links}
            />
            {evidence && (
              <EvidenceView
                key={`evidence ${run.id} ${item.id}`}
                evidence={evidence}
                run={run}
                focus={focus}
                onFocus={(focus) => select({ edition: editionName, item: item.id, focus })}
                links={links}
                sourceOf={(module, place) => lines({ module, place })}
                onOpen={onOpen}
              />
            )}
            {source && (
              <>
                <Box component="pre" sx={{ m: 0, fontSize: 13, whiteSpace: "pre-wrap" }}>
                  {source.code.join("\n")}
                </Box>
                <Link
                  component="button"
                  sx={{ alignSelf: "start" }}
                  onClick={() => onOpen(source.path, source.line)}
                >
                  {source.path}:{source.line}
                </Link>
              </>
            )}
            {item.uses.length > 0 && (
              <Stack
                role="group"
                aria-label="Uses"
                direction="row"
                spacing={0.5}
                useFlexGap
                sx={{ flexWrap: "wrap" }}
              >
                <Typography variant="body2">Uses</Typography>
                {links(item.uses)}
              </Stack>
            )}
          </Stack>
        )}
      </Paper>

      {group(
        "Claims",
        items.filter(({ role }) => role === "claim"),
      )}
      {group(
        "Quotations without a settled place",
        items.filter(({ quotes }) => quotes.some(({ at, state }) => !at && state !== "no edition")),
      )}
      {group(
        "References without a text to compare",
        items.filter(({ quotes }) => quotes.some(({ state }) => state === "no edition")),
      )}
      {group(
        "Editorial additions",
        items.filter(({ role, quotes }) => !quotes.length && additions.includes(role)),
      )}
      {group(
        "Other items without source words",
        items.filter(({ role, quotes }) => !quotes.length && !additions.includes(role)),
      )}
    </Stack>
  );
}

function Remarks({ item }: { item: Item }) {
  return (
    <>
      {item.notes.map((note) => (
        <Typography key={note} variant="body2">
          {note}
        </Typography>
      ))}
      {item.uncertainties.map((doubt) => (
        <Typography key={doubt} variant="body2">
          Uncertain {doubt}
        </Typography>
      ))}
      {item.defects.map((defect) => (
        <Alert key={defect} severity="warning">
          {defect}
        </Alert>
      ))}
    </>
  );
}

/** The passage offset of a point in the page. The page counts UTF-16 units within a piece. */
function offsetAt(node: Node, offset: number): number | undefined {
  const inText = node.nodeType === Node.TEXT_NODE;
  const piece = (inText ? node.parentElement : (node as Element))?.closest("[data-start]");
  if (!piece) return undefined;
  // A point beside the text is before or after all of it.
  const before = inText ? node.textContent!.slice(0, offset) : offset ? piece.textContent! : "";
  return Number(piece.getAttribute("data-start")) + [...before].length;
}
