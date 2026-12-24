import { Button, List, ListItemButton, Paper, Stack, TextField } from "@mui/material";
import { useState } from "react";
import { createFile } from "./client.ts";

type Props = {
  files: string[];
  selected?: string;
  onOpen: (path: string) => void;
  /** Reports what happened, once the workspace has changed. */
  onAdded: (message: string) => void;
  onError: (cause: unknown) => void;
};

export function Files({ files, selected, onOpen, onAdded, onError }: Props) {
  const [name, setName] = useState("");

  async function create() {
    try {
      await createFile(name, "");
      onAdded(`Created ${name}.`);
      onOpen(name);
      setName("");
    } catch (cause) {
      onError(cause);
    }
  }

  /** Imports each file that is new. An existing one stays, so nothing is lost. */
  async function add(chosen: File[]) {
    const refused: string[] = [];
    for (const file of chosen) {
      const path = file.webkitRelativePath || file.name;
      try {
        await createFile(path, file);
      } catch (cause) {
        refused.push((cause as Error).message);
      }
    }
    const count = chosen.length - refused.length;
    onAdded([`Imported ${count} of ${chosen.length} files.`, ...refused].join(" · "));
  }

  const picker = (label: string, folder: boolean) => (
    <Button component="label" variant="outlined">
      {label}
      <input
        type="file"
        hidden
        multiple
        aria-label={label}
        {...(folder ? { webkitdirectory: "" } : {})}
        onChange={(event) => {
          const chosen = [...(event.target.files ?? [])];
          event.target.value = "";
          void add(chosen);
        }}
      />
    </Button>
  );

  return (
    <Stack spacing={2}>
      <Stack direction="row" spacing={2}>
        {picker("Import files", false)}
        {picker("Import folder", true)}
        <TextField
          size="small"
          label="New file"
          placeholder="folder/name.hn"
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <Button disabled={!name} onClick={create}>
          Create
        </Button>
      </Stack>
      <Paper variant="outlined" sx={{ maxHeight: 240, overflow: "auto" }}>
        <List dense disablePadding aria-label="Workspace files">
          {files.map((path) => (
            <ListItemButton key={path} selected={path === selected} onClick={() => onOpen(path)}>
              {path}
            </ListItemButton>
          ))}
        </List>
      </Paper>
    </Stack>
  );
}
