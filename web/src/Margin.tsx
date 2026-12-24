import { useLayoutEffect, useState, type RefObject } from "react";

/** Where the words of the selected note and its connections start in the text. */
export type Ends = { from: number[]; grounds: number[][]; results: number[][] };

type Props = {
  page: RefObject<HTMLElement | null>;
  ends?: Ends;
  /** Anything else that moves the lines. */
  redraw: string;
};

type Arc = { from: number; to: number; kind: "ground" | "result" };

/** Lines in the margin from what a sentence rests on, and to what rests on it. */
export function Margin({ page, ends, redraw }: Props) {
  const [arcs, setArcs] = useState<Arc[]>([]);

  useLayoutEffect(() => {
    const element = page.current;
    if (!element || !ends) return setArcs([]);
    const draw = () => {
      const top = element.getBoundingClientRect().top;
      const heightOf = (start: number) => {
        const line = element.querySelector(`[data-start="${start}"]`)?.getClientRects()[0];
        return line ? line.top + line.height / 2 - top : undefined;
      };
      const own = ends.from.flatMap((start) => heightOf(start) ?? []);
      const arc = (kind: Arc["kind"]) => (starts: number[]): Arc[] => {
        const pairs = starts
          .flatMap((start) => heightOf(start) ?? [])
          .flatMap((other) => own.map((mine) => [other, mine] as const))
          .sort((a, b) => Math.abs(a[0] - a[1]) - Math.abs(b[0] - b[1]));
        const [other, mine] = pairs[0] ?? [];
        // Two sentences on one line need no line between them.
        if (other === undefined || mine === undefined || Math.abs(other - mine) < 8) return [];
        return [kind === "ground" ? { kind, from: other, to: mine } : { kind, from: mine, to: other }];
      };
      setArcs([...ends.grounds.flatMap(arc("ground")), ...ends.results.flatMap(arc("result"))]);
    };
    draw();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(draw);
    observer.observe(element);
    return () => observer.disconnect();
  }, [ends, redraw]);

  if (!arcs.length) return null;
  return (
    <svg className="margin" aria-hidden="true">
      <defs>
        {(["ground", "result"] as const).map((kind) => (
          <marker key={kind} id={`tip-${kind}`} className={kind} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
            <path d="M1 1 7 4 1 7" />
          </marker>
        ))}
      </defs>
      {arcs.map(({ from, to, kind }, index) => {
        const reach = 50 - Math.min(44, 12 + Math.sqrt(Math.abs(to - from)) * 1.4);
        return (
          <path
            key={index}
            className={kind}
            d={`M50 ${from}C${reach} ${from} ${reach} ${to} 50 ${to}`}
            markerEnd={`url(#tip-${kind})`}
          />
        );
      })}
    </svg>
  );
}
