/** Reads the relationships that a report gives. It never adds one of its own. */

export type Link = {
  kind: "warrant" | "leap" | "indeterminate" | "cited" | "proof" | "incomplete" | "countermodel" | "demonstration";
  to: string;
  /** All of these together. An alternative is a link of its own. */
  from: string[];
  /** Assumptions, commitments and definitions that it needs besides. */
  added: string[];
  /** A few words to put beside the passage. */
  label: string;
  /** Who says so. */
  checker: string;
  outcome?: string;
  details: string[];
};

export type Inferences = {
  links: Link[];
  /** Pairs of atoms that the report lists as outside its scope. */
  unassessed: { from: string; to: string }[];
  /** The reading and scope of the report. */
  basis: string;
};

// Reports are read loosely, because each command has its own shape.
type Json = any;

/** More routes than this through one warrant are left to the offline reader. */
const maxRoutes = 20;

export const shorten = (name: string) => name.split(".").at(-1)!;

const listed = (title: string, names?: string[]) =>
  names?.length ? [`${title}: ${names.map(shorten).join(", ")}`] : [];

/** The relationships between the atoms of a narration. */
export function narrated(report: Json): Inferences {
  const { id, version, rules = [] } = report?.hermeneutic ?? {};
  const reading = `${id} v${version}`;
  return {
    basis: report?.scope ? `Reading ${reading} · scope ${report.scope}` : "",
    unassessed: report?.unassessed ?? [],
    links: (report?.relationships ?? []).map((found: Json): Link => {
      const { from, to, kind, rule, reason, bindings, supporting_atoms } = found;
      const failed = kind === "hermeneutical_leap" ? "leap" : kind === "indeterminate" ? kind : undefined;
      const bound = Object.entries(bindings ?? {}).map(([name, value]) => `${name} = ${value}`);
      return {
        kind: failed ?? "warrant",
        from: [from],
        to,
        added: [],
        label: rule ?? failed,
        checker: `Compiler, ${reading}`,
        outcome: kind,
        details: [
          reason,
          rules.find(({ name }: Json) => name === rule)?.gloss,
          bound.length && `Bindings: ${bound.join(", ")}`,
          supporting_atoms?.length && `Supporting atoms: ${supporting_atoms.join(", ")}`,
        ].filter(Boolean),
      };
    }),
  };
}

/** Every way to choose one support for each premise, back to the hypotheses. */
function routesTo(id: number, facts: Json[]): number[][] {
  let routes: number[][] = [[id]];
  for (const group of facts[id].inputs as number[][]) {
    const supports = group.flatMap((input) => routesTo(input, facts)).slice(0, maxRoutes + 1);
    routes = routes
      .flatMap((route) => supports.map((support) => [...new Set([...route, ...support])]))
      .slice(0, maxRoutes + 1);
  }
  return routes;
}

const formula = ({ predicate, args, negative }: Json) =>
  `${negative ? "not " : ""}${shorten(predicate)}(${args.join(", ")})`;

/** What the Rust checker says of one claim. */
function provedInRust(claim: Json): Link[] {
  const { facts, warrants, outcome, diagnostics } = claim;
  const link = (kind: Link["kind"], ids: number[], label: string, details: string[]): Link => {
    const used: Json[] = ids.map((id) => facts[id]);
    const names = (...via: string[]) => [
      ...new Set(used.filter((fact) => via.includes(fact.via)).map((fact) => fact.declaration)),
    ];
    const supposed = used.filter(({ via }) => via === "hypothesis").map(({ result }) => formula(result));
    return {
      kind,
      to: claim.claim,
      from: names("claim"),
      added: names("assumption", "definition"),
      label,
      checker: "Rust checker",
      outcome,
      details: [...(supposed.length ? [`From the hypotheses: ${supposed.join(", ")}`] : []), ...details],
    };
  };
  if (!warrants.length) {
    const steps = facts.filter(({ via }: Json) => via !== "hypothesis");
    if (!steps.length) return [];
    const ids = facts.map(({ id }: Json) => id);
    const messages = diagnostics.map(({ message }: Json) => message);
    return [link("incomplete", ids, "steps that do not reach it", messages)];
  }
  const routes = (warrants as number[]).flatMap((id) => routesTo(id, facts));
  return routes.slice(0, maxRoutes).map((ids, index) =>
    link("proof", ids, routes.length > 1 ? `proof path ${index + 1}` : "proof path", [
      ...(index === maxRoutes - 1 && routes.length > maxRoutes
        ? ["There are more paths. The report has them all."]
        : []),
    ]),
  );
}

/** What Lean says of each piece of evidence, or that it was not asked. */
function judgedInLean(move: Json, checker: string, commitments: Set<string>): Link[] {
  return (move.evidence ?? []).map((evidence: Json): Link => {
    const { name, role, result, used, scope, adds, definitions, rules, problem } = evidence;
    const against = role === "countermodel";
    const grounds: string[] = used?.map(({ ground }: Json) => ground) ?? scope ?? [];
    return {
      kind: against ? "countermodel" : result === "accepted" ? "proof" : "incomplete",
      to: move.claim,
      from: grounds.filter((ground) => !commitments.has(ground)),
      added: [
        ...new Set([...grounds.filter((ground) => commitments.has(ground)), ...(definitions ?? [])]),
      ],
      label: `${role} ${shorten(name)}`,
      checker,
      outcome: result ?? "not checked",
      details: [
        ...(against && result === "accepted" ? ["These grounds hold in it and the claim is false."] : []),
        ...(!against && !used && scope ? ["These grounds are in its scope. The report names none as used."] : []),
        ...(problem ? [problem.message] : []),
        ...listed("Adds to what the text cites", adds?.map((added: Json) => added.name ?? added)),
        ...listed("Rules", rules),
      ],
    };
  });
}

/** The grounds that claims cite, kept apart from what their proofs use. */
export function reconstructed(report: Json, declared: Json[]): Inferences {
  const typed = !report?.library;
  const checker = !typed ? "Rust checker" : report?.lean ? "Lean" : "Not checked";
  const judged = new Map<string, Json>(
    (report?.moves ?? report?.claims ?? []).map((one: Json) => [one.claim, one]),
  );
  const commitments = new Set<string>(
    declared.filter(({ role }) => role === "commitment").map(({ name }) => name),
  );
  const claims = declared.filter(({ role }) => role === "claim");
  const links = claims.flatMap((declaration): Link[] => {
    const { name, cited_grounds, from } = declaration;
    const move = judged.get(name);
    const cited: Link = {
      kind: "cited",
      to: name,
      from: cited_grounds ?? (from ?? []).map((ground: Json) => ground.name),
      added: [],
      label: "cited",
      checker,
      outcome: move?.outcome,
      details: [
        ...(move?.reason ? [move.reason] : []),
        ...listed("Held up by", move?.held_up_by),
        ...listed("Assumed but not considered", move?.not_considered),
      ],
    };
    if (!move) return [cited];
    return [cited, ...(typed ? judgedInLean(move, checker, commitments) : provedInRust(move))];
  });
  const demonstrations = claims
    .filter(({ demonstrates }) => demonstrates)
    .map(
      ({ name, demonstrates }): Link => ({
        kind: "demonstration",
        to: demonstrates,
        from: [name],
        added: [],
        label: `demonstration ${shorten(name)}`,
        checker,
        outcome: judged.get(name)?.outcome,
        details: [],
      }),
    );
  return {
    links: [...links, ...demonstrations],
    unassessed: [],
    basis: typed
      ? report?.hermeneutic
        ? `Hermeneutic ${report.hermeneutic}`
        : ""
      : `Scope ${report.scope}`,
  };
}

export const supporting = (links: Link[], id: string) => links.filter(({ to }) => to === id);
export const relying = (links: Link[], id: string) =>
  links.filter(({ from, added }) => from.includes(id) || added.includes(id));
