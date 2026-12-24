import { Alert, Link } from "@mui/material";
import type { Found } from "./client.ts";

type Props = {
  found: Found;
  /** The file of a module, if it is in the workspace. */
  fileOf?: (module: string) => string | undefined;
  onOpen: (path: string, line?: number) => void;
};

/** What a command said about faulty files, beside the entries that it could still list. */
export function Faults({ found, fileOf, onOpen }: Props) {
  const lines = found.stderr.split("\n").filter(Boolean);
  if (lines.length === 0) return null;
  return (
    <Alert severity="warning" aria-label="Lookup warnings">
      {lines.map((text, index) => {
        // Either `path.hn: Module:line:column: …` or `Module:line:column: …`.
        const [, file, module, line] = /^(?:(\S.*?\.hn): )?(\S+?):(\d+):\d+: /.exec(text) ?? [];
        const path = file ?? (module && fileOf?.(module));
        return (
          <div key={index}>
            {path ? (
              <Link component="button" align="left" onClick={() => onOpen(path, Number(line))}>
                {text}
              </Link>
            ) : (
              text
            )}
          </div>
        );
      })}
    </Alert>
  );
}
