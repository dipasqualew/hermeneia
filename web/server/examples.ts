import type { Example, Settings } from "../src/api.ts";

const none: Omit<Settings, "command" | "entry"> = {
  others: [],
  hermeneutic: "",
  disabledRules: [],
  library: "",
  passage: "",
  editions: [],
};

/** Folders of the repository that can be copied into the workspace, each with a first run. */
export const examples: Example[] = [
  {
    id: "backward-glance",
    title: "The backward glance (narration)",
    book: {
      title: "The Backward Glance",
      author: "After the myth of Orpheus",
      about: "Three sentences. One follows, one leaps.",
    },
    folders: ["fixtures/backward-glance"],
    settings: {
      ...none,
      command: "compile",
      entry: "fixtures/backward-glance/program.hn",
      hermeneutic: "orpheus",
      passage: "fixtures/backward-glance/passage.txt",
    },
  },
  {
    id: "climb",
    title: "The climb: why he looked back (narration)",
    book: {
      title: "The Climb",
      author: "After the myth of Orpheus",
      about: "Why did he look back? Two reasons for one step.",
    },
    folders: ["fixtures/three-readings"],
    settings: {
      ...none,
      command: "compile",
      entry: "fixtures/three-readings/program.hn",
      hermeneutic: "fixtures/three-readings/Readings.Motive.hn",
      passage: "fixtures/three-readings/passage.txt",
    },
  },
  {
    id: "your-father",
    title: "Euthydemus: he is your father (Lean)",
    book: {
      title: "Euthydemus",
      author: "Plato",
      about: "A dog is a father, and he is yours. Is he your father?",
    },
    folders: ["fixtures/euthydemus", "library"],
    settings: {
      ...none,
      command: "verify",
      entry: "fixtures/euthydemus/YourFather.hn",
      library: "library",
      editions: [{ name: "Jowett", path: "fixtures/euthydemus/passage.txt" }],
    },
  },
  {
    id: "seven-checks",
    title: "Aristotle and Plato: replay seven checks (Lean)",
    book: {
      title: "Prior Analytics I.2",
      author: "Aristotle",
      about: "Which statements can be turned around, and what that takes for granted.",
    },
    folders: ["fixtures/aristotle", "fixtures/euthydemus", "library"],
    settings: {
      ...none,
      command: "replay",
      entry: "fixtures/aristotle/WithExistence.hn",
      others: [
        "fixtures/aristotle/WithoutExistence.hn",
        "fixtures/aristotle/UniversalNegative.hn",
        "fixtures/aristotle/ParticularAffirmative.hn",
        "fixtures/aristotle/ParticularNegative.hn",
        "fixtures/euthydemus/YourFather.hn",
      ],
      library: "library",
      editions: [{ name: "Jenkinson", path: "fixtures/aristotle/passage.txt" }],
    },
  },
  {
    id: "encheiridion",
    title: "Epictetus: a first translation and its review (Lean)",
    book: {
      title: "Encheiridion 5",
      author: "Epictetus",
      about: "What disturbs us, with Socrates as the example.",
    },
    folders: [
      "fixtures/typed-translations/encheiridion",
      "fixtures/translations/encheiridion",
      "library",
    ],
    settings: {
      ...none,
      command: "check-sources",
      entry: "fixtures/typed-translations/encheiridion/reviewed/Encheiridion5.WithSocrates.hn",
      library: "library",
      passage: "fixtures/translations/encheiridion/passage.txt",
      editions: [{ name: "Long", path: "fixtures/translations/encheiridion/passage.txt" }],
    },
  },
  {
    id: "voyage",
    title: "Voyage: tracing a broken step (Lean)",
    book: {
      title: "The Voyage",
      author: "A worked example",
      about: "One step breaks, and others wait on it. No source text.",
    },
    folders: ["fixtures/broken-steps"],
    settings: { ...none, command: "verify", entry: "fixtures/broken-steps/Voyage.hn" },
  },
  {
    id: "part-one",
    title: "Spinoza’s Part I (Lean)",
    book: {
      title: "Ethics, Part I",
      author: "Spinoza",
      about: "The whole of Concerning God, from the definitions to the Appendix.",
    },
    folders: ["fixtures/ethics-lean", "fixtures/ethics/source", "library"],
    settings: {
      ...none,
      command: "verify",
      entry: "fixtures/ethics-lean/PartOne.hn",
      library: "library",
      editions: [{ name: "Elwes", path: "fixtures/ethics/source/part-1.txt" }],
    },
  },
  {
    id: "ethics",
    title: "Spinoza’s Ethics: priority of substance (Rust)",
    book: {
      title: "Ethics: the priority of substance",
      author: "Spinoza",
      about: "The first proposition alone, with the definitions behind it.",
    },
    folders: ["fixtures/ethics", "library"],
    settings: {
      ...none,
      command: "check",
      entry: "fixtures/ethics/WithPriority.hn",
      library: "library",
    },
  },
];
