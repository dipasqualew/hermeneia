import { Paper, Typography } from "@mui/material";

export function Output({ label, text }: { label: string; text: string }) {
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
    </section>
  );
}
