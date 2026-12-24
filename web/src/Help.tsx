import { Button, Stack } from "@mui/material";
import { useState } from "react";
import { lookup } from "./client.ts";
import { Output } from "./Output.tsx";

/** What `--version` and `--help` print. */
export function Help({ step }: { step: (work: () => Promise<void>) => Promise<void> }) {
  const [found, setFound] = useState<{ version: string; help: string }>();
  const show = () =>
    step(async () => {
      const [version, help] = await Promise.all([
        lookup({ command: "--version", folders: [] }),
        lookup({ command: "--help", folders: [] }),
      ]);
      setFound({ version: version.stdout, help: help.stdout });
    });
  return (
    <Stack spacing={2}>
      <Button variant="outlined" onClick={show}>
        Show help and version
      </Button>
      {found && (
        <>
          <Output label="hermeneia --version" text={found.version} />
          <Output label="hermeneia --help" text={found.help} />
        </>
      )}
    </Stack>
  );
}
