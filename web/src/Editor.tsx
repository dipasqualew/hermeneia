import { Button, Link, Typography } from "@mui/material";
import { useEffect, useRef } from "react";
import { Icon } from "./Icon.tsx";
import { isOriginal } from "./api.ts";

/** A file of the workspace, or the copy of one that a run read. */
export type Opened = {
  /** Differs each time that a file is opened. */
  opening: number;
  draft?: boolean;
  path: string;
  text: string;
  saved: string;
  url: string;
  readOnly: boolean;
  /** The line to show, counted from 1. */
  line?: number;
};

const lineHeight = 24;

type Props = {
  file: Opened;
  loading: boolean;
  onChange: (text: string) => void;
  onSave: () => void;
};

export function Editor({ file, loading, onChange, onSave }: Props) {
  const area = useRef<HTMLTextAreaElement>(null);
  const gutter = useRef<HTMLDivElement>(null);
  const { path, text, saved, url, readOnly, line } = file;

  const lines = text.split(/\r?\n/);
  const count = lines.length;
  // A mirror keeps line numbers aligned with wrapped text. Avoid a large DOM for long files.
  const numbered = count <= 2000;

  // Select the faulty line when a file is opened at one, but not on each key.
  useEffect(() => {
    if (!line || !area.current) return;
    const lines = area.current.value.split("\n");
    const start = lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    area.current.focus();
    area.current.setSelectionRange(start, start + (lines[line - 1] ?? "").length);
    const row = gutter.current?.children[line - 1] as HTMLElement | undefined;
    if (row) area.current.scrollTop = row.offsetTop - 3 * lineHeight;
  }, []);

  return (
    <section className="pane editor" aria-label="Editor">
      <div className="pane-head">
        <Icon name="file" />
        <Typography variant="subtitle2" component="h2" title={path} noWrap>
          {path}
          {line && `, line ${line}`}
        </Typography>
        {readOnly && (
          <small>{isOriginal(path) && url.startsWith("/api/file") ? "Original" : "Run copy"}</small>
        )}
        {text !== saved && <small>Unsaved</small>}
      </div>
      <div className="source">
        {numbered && (
          <div aria-hidden="true" ref={gutter} className="lines">
            {lines.map((line, index) => (
              <div key={index} data-line={index + 1}>
                {line || " "}
              </div>
            ))}
          </div>
        )}
        <textarea
          ref={area}
          aria-label="File text"
          value={text}
          readOnly={readOnly || loading}
          spellCheck={false}
          placeholder="Paste a .hn program or drop a file here…"
          onScroll={(event) => {
            if (gutter.current) gutter.current.scrollTop = event.currentTarget.scrollTop;
          }}
          onChange={(event) => {
            // A text area drops carriage returns, which would move every offset in a passage.
            const edited = event.target.value;
            onChange(saved.includes("\r\n") ? edited.replaceAll("\n", "\r\n") : edited);
          }}
        />
      </div>
      <div className="pane-foot">
        <span>
          {count} {count === 1 ? "line" : "lines"}
        </span>
        {!readOnly && (
          <Button size="small" disabled={text === saved} onClick={onSave}>
            Save
          </Button>
        )}
        {!file.draft && (
          <Link href={url} download underline="hover">
            {readOnly ? "Download copy" : "Export saved file"}
          </Link>
        )}
      </div>
    </section>
  );
}
