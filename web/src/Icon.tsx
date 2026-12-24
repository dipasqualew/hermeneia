const paths = {
  book: "M12 6C9 4 6 3 2 4v15c4-1 7 0 10 2 3-2 6-3 10-2V4c-4-1-7 0-10 2v15M6 8l2 .5M6 12l2 .5M16 8.5l2-.5M16 12.5l2-.5",
  files: "M2 7V5a1 1 0 0 1 1-1h6l2 3h10a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V7ZM2 10h20",
  history: "M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2",
  upload: "M12 16V3m-5 5 5-5 5 5M3 15v4a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-4",
  file: "M5 2h9l5 5v15H5ZM14 2v6h5M9 12h6m-6 4h4",
  settings:
    "M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 0 1 4 0ZM17 17a2 2 0 1 1-4 0 2 2 0 0 1 4 0Z",
  play: "M6 4v16l13-8Z",
  results: "M4 5h16M4 12h8m-8 7h6m4-3 3 3 5-7",
  down: "m6 9 6 6 6-6",
  back: "m14 6-6 6 6 6",
  close: "m6 6 12 12M18 6 6 18",
  contents: "M4 6h2m3 0h11M4 12h2m3 0h11M4 18h2m3 0h11",
  notes: "M3 4h18v16H3ZM15 4v16",
  marks: "M4 20h16M7 15 15 4l3 2-8 11-4 1Z",
};

export function Icon({ name }: { name: keyof typeof paths }) {
  return (
    <svg
      aria-hidden="true"
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill={name === "play" ? "currentColor" : "none"}
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={paths[name]} />
    </svg>
  );
}
