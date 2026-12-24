import {
  Button,
  Checkbox,
  FormControlLabel,
  List,
  ListItemButton,
  MenuItem,
  Stack,
  TextField,
  Typography,
} from "@mui/material";
import { useState } from "react";
import type { Settings } from "./api.ts";
import { createFile, fileUrl, loadText, lookup, type Found } from "./client.ts";
import { Output } from "./Output.tsx";
import { extractModules, planChecks, type Module } from "./reply.ts";
import { moduleFolders } from "./SettingsForm.tsx";

type Props = {
  files: string[];
  settings: Settings;
  onChange: (settings: Settings) => void;
  step: (work: () => Promise<void>) => Promise<void>;
  onOpen: (path: string) => void;
  onAdded: (message: string) => Promise<void>;
};

export function Translation({ files, settings, onChange, step, onOpen, onAdded }: Props) {
  const [typed, setTyped] = useState(false);
  const [calculus, setCalculus] = useState("classical");
  const [leftOut, setLeftOut] = useState("");
  const [packet, setPacket] = useState<{ found: Found; passage: string }>();
  const [folder, setFolder] = useState("translations/first");
  const [reply, setReply] = useState("");
  const [returned, setReturned] = useState<{ folder: string; modules: Module[] }>();
  const { hermeneutic, disabledRules, library, passage } = settings;

  const generate = () =>
    step(async () => {
      setPacket(undefined);
      const text = passage ? await loadText(fileUrl(passage)) : "";
      const usesLibrary = library && (typed || hermeneutic.endsWith(".hn"));
      const found = await lookup({
        command: "packet",
        typed,
        hermeneutic: typed ? calculus : hermeneutic,
        disabledRules: typed
          ? leftOut.split(/\s+/).filter(Boolean)
          : disabledRules.filter(Boolean),
        folders: usesLibrary ? [library] : [],
      });
      setPacket({ found, passage: text });
    });

  const copy = (text: string) => step(() => navigator.clipboard.writeText(text));

  const savePacket = () =>
    step(async () => {
      await createFile(`${folder}/packet.md`, packet!.found.stdout);
      await onAdded(`Saved ${folder}/packet.md.`);
    });

  /** Keeps what arrived in `original/`, and puts a copy of its modules in `reviewed/`. */
  const keep = (arrived: { name: string; body: Blob }[]) =>
    step(async () => {
      const taken = [`${folder}/original/`, `${folder}/reviewed/`];
      if (files.some((path) => taken.some((start) => path.startsWith(start)))) {
        throw new Error(`${folder} already has a translation. Choose another folder.`);
      }
      const isModule = ({ name }: { name: string }) => name.endsWith(".hn");
      const given = arrived.filter(isModule);
      const originals = [...arrived];
      if (given.length === 0) {
        const texts = await Promise.all(arrived.map(({ body }) => body.text()));
        for (const { name, text } of extractModules(texts.join("\n"))) {
          const module = { name, body: new Blob([text]) };
          given.push(module);
          originals.push(module);
        }
      }
      for (const { name, body } of originals) await createFile(`${folder}/original/${name}`, body);
      for (const { name, body } of given) await createFile(`${folder}/reviewed/${name}`, body);
      const modules = await Promise.all(
        given.map(async ({ name, body }) => ({ name, text: await body.text() })),
      );
      setReturned({ folder, modules });
      setReply("");
      await onAdded(
        modules.length > 0
          ? `Kept the original, and made a copy of ${modules.length} modules to review.`
          : `Kept the reply in ${folder}/original. No modules were found in it.`,
      );
    });

  const texts = files.filter((path) => !path.endsWith(".hn"));
  const pick = (label: string, value: string, options: string[], set: (value: string) => void) => (
    <TextField
      select
      fullWidth
      label={label}
      value={value}
      onChange={(event) => set(event.target.value)}
    >
      <MenuItem value="">(none)</MenuItem>
      {[...new Set([...(value ? [value] : []), ...options])].map((option) => (
        <MenuItem key={option} value={option}>
          {option}
        </MenuItem>
      ))}
    </TextField>
  );

  return (
    <Stack spacing={2}>
      <FormControlLabel
        control={<Checkbox checked={typed} onChange={(_, checked) => setTyped(checked)} />}
        label="Ask for typed modules, for Lean"
      />
      {typed ? (
        <>
          <TextField
            label="Calculus"
            value={calculus}
            onChange={(event) => setCalculus(event.target.value)}
          />
          {pick("Library of senses", library, moduleFolders(files), (library) =>
            onChange({ ...settings, library }),
          )}
          <TextField
            label="Rules to leave out"
            value={leftOut}
            onChange={(event) => setLeftOut(event.target.value)}
          />
          <Typography variant="body2">
            The packet only offers these rules and senses. The entry module that comes back decides
            which rules and grounds are used.
          </Typography>
        </>
      ) : (
        <Typography variant="body2">
          For the reading {hermeneutic || "(none chosen)"}
          {disabledRules.length > 0 && `, without ${disabledRules.join(", ")}`}
        </Typography>
      )}
      {pick("Text to translate", passage, texts, (passage) => onChange({ ...settings, passage }))}
      <TextField
        label="Translation folder"
        value={folder}
        onChange={(event) => setFolder(event.target.value)}
      />
      <Button variant="outlined" disabled={!typed && !hermeneutic} onClick={generate}>
        Make the packet
      </Button>
      {packet && (
        <>
          <Output label={`hermeneia ${packet.found.args.join(" ")}`} text={packet.found.stdout} />
          <Stack direction="row" spacing={2}>
            <Button onClick={() => copy(packet.found.stdout)}>Copy packet</Button>
            <Button onClick={savePacket}>Save packet</Button>
            <Button disabled={!packet.passage} onClick={() => copy(packet.passage)}>
              Copy text
            </Button>
          </Stack>
          {packet.passage && <Output label="Text to paste after the packet" text={packet.passage} />}
          <Typography variant="body2">
            Paste both into a chat of your choice. Hermeneia contacts no model.
          </Typography>
        </>
      )}
      <TextField
        multiline
        minRows={3}
        maxRows={12}
        label="Pasted reply"
        value={reply}
        onChange={(event) => setReply(event.target.value)}
      />
      <Stack direction="row" spacing={2}>
        <Button
          variant="outlined"
          disabled={!reply}
          onClick={() => keep([{ name: "reply.md", body: new Blob([reply]) }])}
        >
          Keep the pasted reply
        </Button>
        <Button component="label" variant="outlined">
          Import a reply or its modules
          <input
            type="file"
            hidden
            multiple
            aria-label="Import a reply or its modules"
            onChange={(event) => {
              const chosen = [...(event.target.files ?? [])];
              event.target.value = "";
              if (chosen.length > 0) void keep(chosen.map((body) => ({ name: body.name, body })));
            }}
          />
        </Button>
      </Stack>
      {returned && returned.modules.length > 0 && (
        <section aria-label="Returned translation">
          <Typography variant="body2">
            Edit the copy, choose a check here, then press Run. The original cannot be changed.
          </Typography>
          <List dense aria-label="Copy to review">
            {returned.modules.map(({ name }) => (
              <ListItemButton key={name} onClick={() => onOpen(`${returned.folder}/reviewed/${name}`)}>
                {name}
              </ListItemButton>
            ))}
          </List>
          <List dense aria-label="Checks">
            {planChecks(returned.folder, returned.modules, settings).map((check) => (
              <ListItemButton
                key={check.label}
                selected={
                  settings.command === check.settings.command &&
                  settings.entry === check.settings.entry
                }
                onClick={() => onChange(check.settings)}
              >
                {check.label}
              </ListItemButton>
            ))}
          </List>
        </section>
      )}
    </Stack>
  );
}
