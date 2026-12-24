// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import type { RunDetail, RunResult, Settings } from "../src/api.ts";
import { Workbench } from "../src/Workbench.tsx";
import type { Review } from "../src/passage.ts";
import { PassageView } from "../src/PassageView.tsx";
import { findInput, summarise } from "../src/RunView.tsx";

const settings: Settings = {
  command: "verify",
  entry: "work/One.hn",
  others: [],
  hermeneutic: "",
  disabledRules: [],
  library: "library",
  passage: "",
  editions: [],
};
const detail = (result: RunResult): RunDetail => ({
  id: "run-1",
  settings,
  args: ["verify", "work/One.hn"],
  inputs: { "work/One.hn": "", "library/Std.Two.hn": "" },
  outputs: [],
  changed: [],
  result,
});

const text = "typed module One\nfaulty\nlast\n";

/** Answers as the server would, except that `run` answers for a run. */
function serve(run: () => Promise<Response>) {
  const saved = vi.fn();
  vi.stubGlobal("fetch", async (path: string, init?: RequestInit) => {
    if (path === "/api/examples") {
      return Response.json([{ id: "one", title: "One", folders: [], settings }]);
    }
    if (path === "/api/files") return Response.json(["work/One.hn"]);
    if (path === "/api/runs") return init?.method === "POST" ? run() : Response.json([]);
    if (path.startsWith("/api/file?") && init?.method === "PUT") saved(init.body);
    return path.startsWith("/api/file?") ? new Response(text) : Response.json({});
  });
  render(<Workbench onRead={() => {}} />);
  return saved;
}

async function openCopy() {
  fireEvent.click(await screen.findByRole("button", { name: /Try an example/ }));
  await screen.findByRole("heading", { name: "work/One.hn" });
  return screen.getByLabelText("File text") as HTMLTextAreaElement;
}
const press = () => fireEvent.click(screen.getByRole("button", { name: "Run" }));

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test.each<[RunResult, string]>([
  [{ kind: "finished", exitCode: 0, stdout: "{}", stderr: "" }, "Exit code 0: the run completed"],
  [{ kind: "finished", exitCode: 1, stdout: "{}", stderr: "" }, "Exit code 1: faults found"],
  [{ kind: "finished", exitCode: 2, stdout: "", stderr: "" }, "Exit code 2: usage error"],
  [{ kind: "finished", exitCode: 3, stdout: "{}", stderr: "no lean" }, "Exit code 3: backend error"],
  [{ kind: "finished", exitCode: 70, stdout: "{}", stderr: "" }, "Exit code 70: internal compiler"],
  [{ kind: "not_started", message: "ENOENT" }, "did not start: ENOENT"],
  [{ kind: "not_finished", message: "too slow", stdout: "", stderr: "" }, "did not finish: too slow"],
])("shows %o", async (result, expected) => {
  serve(async () => Response.json(detail(result)));
  await openCopy();
  press();
  expect((await screen.findByRole("alert")).textContent).toContain(expected);
});

test("shows output as text, never as markup", async () => {
  const stdout = '{"status":"error","text":"<img src=x>"}';
  serve(async () => Response.json(detail({ kind: "finished", exitCode: 1, stdout, stderr: "" })));
  await openCopy();
  press();
  expect(await screen.findByText(stdout)).toBeTruthy();
  expect(document.querySelector("img")).toBeNull();
});

test("shows markup in a quotation as text", () => {
  const passage = '<img src=x onerror="alert(1)"> he said.';
  render(
    <PassageView
      review={{
        editions: [{ name: "One", status: "passed", attribution: [], file: "p.txt" }],
        items: [],
        inferences: { links: [], unassessed: [], basis: "" },
      } satisfies Review}
      trail={[{ edition: "One" }]}
      onTrail={() => {}}
      report={undefined}
      run={detail({ kind: "not_started", message: "" })}
      texts={{ "p.txt": passage }}
      fileOf={() => undefined}
      onOpen={() => {}}
    />,
  );
  expect(screen.getByRole("group", { name: "Passage" }).textContent).toBe(passage);
  expect(document.querySelector("img")).toBeNull();
});

test("a failure to run takes the earlier result away", async () => {
  const run = vi.fn(async () =>
    Response.json(detail({ kind: "finished", exitCode: 0, stdout: "{}", stderr: "" })),
  );
  serve(run);
  await openCopy();
  press();
  await screen.findByText(/Exit code 0/);
  run.mockRejectedValue(new Error("connection lost"));
  press();
  await screen.findByText("connection lost");
  expect(screen.queryByText(/Exit code 0/)).toBeNull();
});

test("shows a running state, and can run again after a failure", async () => {
  let fail!: (cause: Error) => void;
  const run = vi.fn(() => new Promise<Response>((_, reject) => (fail = reject)));
  serve(run);
  await openCopy();
  press();
  expect(await screen.findByRole("button", { name: "Running…" })).toHaveProperty("disabled", true);
  await vi.waitFor(() => expect(run).toHaveBeenCalledTimes(1));
  fail(new Error("connection lost"));
  expect((await screen.findByRole("alert")).textContent).toContain("connection lost");
  press();
  await vi.waitFor(() => expect(run).toHaveBeenCalledTimes(2));
});

test("saves an edit before the run, and opens an error at its line", async () => {
  const stderr = "One:2:1: syntax_error: unknown declaration";
  const saved = serve(async () =>
    Response.json(detail({ kind: "finished", exitCode: 1, stdout: "", stderr })),
  );
  fireEvent.change(await openCopy(), { target: { value: "edited" } });
  press();
  fireEvent.click(await screen.findByRole("button", { name: "work/One.hn:2:1" }));
  expect(saved).toHaveBeenCalledWith("edited");
  await screen.findByText(/work\/One\.hn, line 2/);
  const area = screen.getByLabelText("File text") as HTMLTextAreaElement;
  expect(text.slice(area.selectionStart, area.selectionEnd)).toBe("faulty");
});

test("finds the file of a diagnostic by its path, file name or module", () => {
  const run = detail({ kind: "not_started", message: "" });
  expect(findInput("work/One.hn", run)).toBe("work/One.hn");
  expect(findInput("One.hn", run)).toBe("work/One.hn");
  expect(findInput("Std.Two", run)).toBe("library/Std.Two.hn");
  expect(findInput("AnotherName", run)).toBe("work/One.hn");
});

test("keeps sources, form and judgements apart", () => {
  const finished = (exitCode: number, report: unknown) =>
    ({ kind: "finished", exitCode, stdout: JSON.stringify(report), stderr: "" }) as const;
  expect(summarise("check-sources", finished(1, { status: "defects_found" }))).toEqual([
    ["Source fidelity", "defects_found"],
  ]);
  expect(summarise("verify", finished(1, { status: "syntax_error" }))).toEqual([
    ["Well-formedness", "syntax_error"],
  ]);
  expect(summarise("verify", finished(3, { status: "backend_error" }))).toEqual([
    ["Report", "backend_error"],
  ]);
  const moves = [{ outcome: "verified" }, { outcome: "unwarranted_in_scope" }];
  expect(summarise("verify", finished(0, { status: "judged", moves }))).toEqual([
    ["Well-formedness", "no fault reported"],
    ["Logical outcomes", "1 verified, 1 unwarranted_in_scope"],
  ]);
});

test("ignores Finder files before uploading a folder", async () => {
  const { importFiles } = await import("../src/Files.tsx");
  const send = vi.fn(async () => Response.json({}));
  vi.stubGlobal("fetch", send);
  const chosen = [".DS_Store", "._One.hn", "One.txt"].map((name) => new File(["test"], name));
  expect(await importFiles(chosen, [])).toEqual({ imported: ["One.txt"], refused: [] });
  expect(send).toHaveBeenCalledTimes(1);
});
