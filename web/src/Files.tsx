import { Button, List, ListItemButton, Stack, TextField } from "@mui/material";
import { useRef, useState } from "react";
import { createFile, fileUrl, importModule, loadText } from "./client.ts";
import { isMetadata } from "./api.ts";
import { Icon } from "./Icon.tsx";

export function availableName(name: string, files: string[]) {
  const dot = name.lastIndexOf(".");
  const base = dot > 0 ? name.slice(0, dot) : name;
  let path = name;
  for (let n = 2; files.includes(path); n++) path = `${base} (${n})${name.slice(base.length)}`;
  return path;
}

/** Preserve existing copies, including edits made since the previous import. */
export async function importFiles(chosen: File[], files: string[]) {
  chosen = chosen.filter((file) => !isMetadata(file.name));
  const imported: string[] = [];
  const refused: string[] = [];
  for (const file of chosen) {
    let path = file.webkitRelativePath || file.name;
    try {
      if (chosen.length === 1 && !file.webkitRelativePath && path.endsWith(".hn")) {
        const bundled = await importModule(file);
        if (bundled) return { imported: [bundled], refused };
      }
      if (files.includes(path)) {
        const text = new TextDecoder("utf-8", { ignoreBOM: true, fatal: true }).decode(
          await file.arrayBuffer(),
        );
        if (text === (await loadText(fileUrl(path)))) {
          imported.push(path);
          continue;
        }
        if (file.webkitRelativePath)
          throw new Error(`${path} already exists. Kept the workspace copy.`);
        path = availableName(path, [...files, ...imported]);
      }
      await createFile(path, file);
      imported.push(path);
    } catch (cause) {
      refused.push((cause as Error).message);
    }
  }
  return { imported, refused };
}

export function ImportButton({
  folder,
  onImport,
  disabled,
}: {
  folder?: boolean;
  onImport: (files: File[]) => void;
  disabled?: boolean;
}) {
  const input = useRef<HTMLInputElement>(null);
  const label = folder ? "Import folder" : "Import file";
  return (
    <>
      <Button
        variant="outlined"
        disabled={disabled}
        startIcon={<Icon name="upload" />}
        onClick={() => input.current?.click()}
      >
        {label}
      </Button>
      <input
        type="file"
        ref={input}
        hidden
        multiple
        aria-label={label}
        {...(folder ? { webkitdirectory: "" } : {})}
        onChange={(event) => {
          const chosen = [...(event.target.files ?? [])];
          event.target.value = "";
          if (chosen.length) onImport(chosen);
        }}
      />
    </>
  );
}

type Props = {
  files: string[];
  selected?: string;
  onOpen: (path: string) => void;
  onCreate: (path: string) => void;
  onImport: (files: File[]) => void;
};

export function Files({ files, selected, onOpen, onCreate, onImport }: Props) {
  const [name, setName] = useState("");
  return (
    <Stack spacing={2}>
      <Stack direction="row" spacing={1} useFlexGap sx={{ flexWrap: "wrap" }}>
        <ImportButton folder onImport={onImport} />
        <TextField
          size="small"
          label="New file"
          placeholder="folder/name.hn"
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <Button disabled={!name} onClick={() => onCreate(name)}>
          Create
        </Button>
      </Stack>
      {files.length === 0 && <span>Your imported and saved files will appear here.</span>}
      <List dense disablePadding aria-label="Workspace files">
        {files.map((path) => (
          <ListItemButton key={path} selected={path === selected} onClick={() => onOpen(path)}>
            {path}
          </ListItemButton>
        ))}
      </List>
    </Stack>
  );
}
