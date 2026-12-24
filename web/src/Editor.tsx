import { Button, Link, Stack, Typography } from "@mui/material";
import { useEffect, useRef } from "react";
import { isOriginal } from "./api.ts";

/** A file of the workspace, or the copy of one that a run read. */
export type Opened = {
  /** Differs each time that a file is opened. */
  opening: number;
  path: string;
  text: string;
  saved: string;
  url: string;
  readOnly: boolean;
  /** The line to show, counted from 1. */
  line?: number;
};

const lineHeight = 20;

type Props = { file: Opened; onChange: (text: string) => void; onSave: () => void };

export function Editor({ file, onChange, onSave }: Props) {
  const area = useRef<HTMLTextAreaElement>(null);
  const { path, text, saved, url, readOnly, line } = file;

  // Select the faulty line when a file is opened at one, but not on each key.
  useEffect(() => {
    if (!line || !area.current) return;
    const lines = area.current.value.split("\n");
    const start = lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    area.current.focus();
    area.current.setSelectionRange(start, start + (lines[line - 1] ?? "").length);
    area.current.scrollTop = (line - 4) * lineHeight;
  }, []);

  return (
    <Stack spacing={1}>
      <Typography variant="subtitle1" component="h3">
        {path}
        {readOnly
          ? isOriginal(path) && url.startsWith("/api/file")
            ? " (original, kept as it arrived)"
            : " (as the run read it)"
          : text === saved ? "" : " (not saved)"}
        {line && `, line ${line}`}
      </Typography>
      <textarea
        ref={area}
        aria-label="File text"
        value={text}
        readOnly={readOnly}
        spellCheck={false}
        wrap="off"
        rows={20}
        style={{ font: `13px/${lineHeight}px monospace`, padding: 8 }}
        onChange={(event) => {
          // A text area drops carriage returns, which would move every offset in a passage.
          const edited = event.target.value;
          onChange(saved.includes("\r\n") ? edited.replaceAll("\n", "\r\n") : edited);
        }}
      />
      <Stack direction="row" spacing={2} sx={{ alignItems: "center" }}>
        {!readOnly && (
          <Button variant="outlined" disabled={text === saved} onClick={onSave}>
            Save
          </Button>
        )}
        <Link href={url} download>
          {readOnly ? "Download this copy" : "Export the saved file"}
        </Link>
      </Stack>
    </Stack>
  );
}
