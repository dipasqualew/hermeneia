import { Link, Paper, Typography } from "@mui/material";

type Props = {
  label: string;
  text: string;
  /** Offers the text as a file with this name. */
  saveAs?: string;
};

export function Output({ label, text, saveAs }: Props) {
  return (
    <section aria-label={label}>
      <Typography variant="overline">{label}</Typography>
      <Paper
        variant="outlined"
        component="pre"
        role="code"
        sx={{ m: 0, p: 2, maxHeight: 480, overflow: "auto", fontSize: 13 }}
      >
        {text || "(empty)"}
      </Paper>
      {saveAs && (
        <Link href={`data:text/plain;charset=utf-8,${encodeURIComponent(text)}`} download={saveAs}>
          Download {saveAs}
        </Link>
      )}
    </section>
  );
}
