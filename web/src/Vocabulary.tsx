import { Autocomplete, Button, Link, Paper, Stack, TextField, Typography } from "@mui/material";
import { useState } from "react";
import { lookup, type Found } from "./client.ts";
import { Faults } from "./Faults.tsx";
import { Output } from "./Output.tsx";
import { moduleFolders } from "./SettingsForm.tsx";

type Place = { module: string; span: { line: number } };
type Use = Place & { by: string; role: string; through?: string; words: string[] };
type Sense = Place & {
  id: string;
  role: string;
  signature: string;
  note: string | null;
  depends_on: string[];
  permitted_under: string[] | null;
  restricted_by: string[];
  uses: Use[];
};

type Props = {
  files: string[];
  step: (work: () => Promise<void>) => Promise<void>;
  onOpen: (path: string, line?: number) => void;
};

export function Vocabulary({ files, step, onOpen }: Props) {
  const [folders, setFolders] = useState<string[]>([]);
  const [words, setWords] = useState("");
  const [found, setFound] = useState<{ folders: string[]; text: Found; json: Found }>();
  const [form, setForm] = useState<"text" | "json">();

  const search = () =>
    step(async () => {
      setFound(undefined);
      const terms = words.split(/\s+/).filter(Boolean);
      const question = { command: "vocabulary", folders, words: terms } as const;
      const [text, json] = await Promise.all([
        lookup(question),
        lookup({ ...question, json: true }),
      ]);
      setFound({ folders, text, json });
    });

  const fileOf = (module: string) =>
    found?.folders
      .map((folder) => (folder === "." ? `${module}.hn` : `${folder}/${module}.hn`))
      .find((path) => files.includes(path));
  const link = (label: string, { module, span }: Place) => {
    const path = fileOf(module);
    if (!path) return `${label} (${module}:${span.line})`;
    return (
      <Link component="button" align="left" onClick={() => onOpen(path, span.line)}>
        {label}
      </Link>
    );
  };
  const senses: Sense[] = found ? JSON.parse(found.json.stdout).senses : [];

  return (
    <Stack spacing={2}>
      <Autocomplete
        multiple
        options={moduleFolders(files)}
        value={folders}
        onChange={(_, chosen) => setFolders(chosen)}
        renderInput={(props) => <TextField {...props} label="Folders of modules" />}
      />
      <Stack direction="row" spacing={2}>
        <TextField
          fullWidth
          label="Words to look up"
          helperText="Separate the words with spaces. Leave it empty to list every sense."
          value={words}
          onChange={(event) => setWords(event.target.value)}
        />
        <Button variant="outlined" disabled={folders.length === 0} onClick={search}>
          Search
        </Button>
      </Stack>
      {found && (
        <section aria-label="Senses found">
          <Faults found={found.text} fileOf={fileOf} onOpen={onOpen} />
          <Typography variant="body2">{senses.length} found</Typography>
          {senses.map((sense) => (
            <Paper
              key={sense.id}
              variant="outlined"
              component="article"
              aria-label={sense.id}
              sx={{ p: 2, my: 1 }}
            >
              <Typography>
                {sense.role} {link(sense.signature, sense)}
              </Typography>
              {sense.note && <Typography variant="body2">{sense.note}</Typography>}
              <Typography variant="body2">
                Depends on: {sense.depends_on.join(", ") || "nothing"} · Permitted under:{" "}
                {sense.permitted_under?.join(", ") ?? "any hermeneutic"}
                {sense.restricted_by.length > 0 &&
                  ` · Restricted by: ${sense.restricted_by.join(", ")}`}
              </Typography>
              {sense.uses.map((use, index) => (
                <Typography key={index} variant="body2" sx={{ pl: 2 }}>
                  {use.role} {link(use.by, use)}
                  {use.through && `, through ${use.through}`}{" "}
                  {use.words.map((quoted) => `“${quoted}”`).join(" ")}
                </Typography>
              ))}
            </Paper>
          ))}
          <Button onClick={() => setForm(form === "text" ? undefined : "text")}>Text</Button>
          <Button onClick={() => setForm(form === "json" ? undefined : "json")}>JSON</Button>
          {form && (
            <Output
              label={`hermeneia ${found[form].args.join(" ")}`}
              text={found[form].stdout}
              saveAs={form === "json" ? "vocabulary.json" : "vocabulary.txt"}
            />
          )}
        </section>
      )}
    </Stack>
  );
}
