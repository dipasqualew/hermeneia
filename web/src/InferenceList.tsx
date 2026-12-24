import { Box, MenuItem, Paper, Stack, TextField, Typography } from "@mui/material";
import { useState, type ReactNode } from "react";
import { relying, supporting, type Inferences, type Link } from "./inferences.ts";
import type { Item } from "./passage.ts";

export const colours = { support: "#c8e6c9", reliance: "#e1bee7" };

const titles: Record<Link["kind"], string> = {
  warrant: "Warrant",
  leap: "No warrant",
  indeterminate: "Cannot be assessed",
  cited: "Cited grounds",
  proof: "Used by a proof",
  incomplete: "Not a finished proof",
  countermodel: "Countermodel",
  demonstration: "Demonstration",
};

type Props = {
  item: Item;
  items: Item[];
  inferences: Inferences;
  /** Shows items as buttons that select them. */
  links: (ids: string[]) => ReactNode;
};

/** The same relationships as beside the passage, with what the report says of each. */
export function InferenceList({ item, items, inferences, links }: Props) {
  const [other, setOther] = useState("");
  const { basis, unassessed } = inferences;
  const before = supporting(inferences.links, item.id);
  const after = relying(inferences.links, item.id);
  const others = items.filter(({ id, role }) => role === "atom" && id !== item.id);
  const isPair = ({ from, to }: { from: string | string[]; to: string }) =>
    (from.includes(item.id) && to === other) || (from.includes(other) && to === item.id);
  const between = inferences.links.filter(isPair);
  const outside = unassessed.find(isPair);

  const show = (link: Link, index: number) => (
    <Paper
      key={index}
      variant="outlined"
      sx={{ p: 1, mb: 1 }}
      role="listitem"
      aria-label={link.label}
    >
      <Typography variant="body2">
        <strong>{titles[link.kind]}</strong>
        {link.label !== "cited" && ` · ${link.label}`}
        {link.outcome && ` · ${link.outcome}`} · {link.checker}
      </Typography>
      <Stack direction="row" spacing={0.5} useFlexGap sx={{ flexWrap: "wrap", my: 0.5 }}>
        {link.from.length > 0 ? links(link.from) : <span>no other claim or premise</span>}
        <span>→</span>
        {links([link.to])}
      </Stack>
      {link.added.length > 0 && (
        <Stack direction="row" spacing={0.5} useFlexGap sx={{ flexWrap: "wrap" }}>
          <Typography variant="body2">With assumptions and definitions</Typography>
          {links(link.added)}
        </Stack>
      )}
      {link.details.map((detail) => (
        <Typography key={detail} variant="body2">
          {detail}
        </Typography>
      ))}
    </Paper>
  );
  const section = (title: string, colour: string, found: Link[]) =>
    found.length > 0 && (
      <Box role="list" aria-label={title}>
        <Typography variant="subtitle2" sx={{ bgcolor: colour, px: 1, mb: 1 }}>
          {title}
        </Typography>
        {found.map(show)}
      </Box>
    );

  return (
    <Stack spacing={1}>
      {basis && before.length + after.length > 0 && <Typography variant="caption">{basis}</Typography>}
      {section("Grounds and evidence", colours.support, before)}
      {section("Where it is used", colours.reliance, after)}
      {item.role === "atom" && others.length > 0 && (
        <>
          <TextField
            select
            size="small"
            label="Inspect a pair with"
            value={other}
            onChange={(event) => setOther(event.target.value)}
          >
            {others.map(({ id, quotes }) => (
              <MenuItem key={id} value={id}>
                {id} {quotes[0]?.words}
              </MenuItem>
            ))}
          </TextField>
          {other && (
            <Box role="list" aria-label="Pair">
              {between.map(show)}
              {between.length === 0 && (
                <Typography role="listitem" variant="body2">
                  {outside
                    ? `${outside.from} → ${outside.to}: unassessed. It is outside the scope, so this is neither a warrant nor a leap.`
                    : "The report says nothing about this pair."}
                </Typography>
              )}
            </Box>
          )}
        </>
      )}
    </Stack>
  );
}
