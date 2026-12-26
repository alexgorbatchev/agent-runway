import type { ReactElement } from "react";

const LINE = "w-6";
const DOT = "size-2.5 rounded-full";
const ENTRIES = [
  { name: "Used", mark: `${LINE} border-t-2 border-chart-1` },
  { name: "Estimated, before tracking began", mark: `${LINE} border-t-2 border-dotted border-muted-foreground` },
  { name: "Latest reading", mark: `${DOT} bg-chart-1` },
  { name: "Projected at the current burn rate", mark: `${LINE} border-t-2 border-dotted border-chart-1` },
  { name: "Expected to run out", mark: `${DOT} bg-destructive` },
  { name: "Even pace since the last reset", mark: "h-3 border-l-2 border-foreground" },
  { name: "Limit, 100%", mark: `${LINE} border-t border-dashed border-muted-foreground` },
];

/** One legend for every chart on the page. */
export function ChartKey(): ReactElement {
  return (
    <ul
      aria-label="Chart legend"
      data-testid="ChartKey"
      className="grid gap-x-6 gap-y-2 text-sm text-muted-foreground sm:grid-cols-2 lg:grid-cols-3"
    >
      {ENTRIES.map(({ name, mark }) => (
        <li key={name} className="flex items-center gap-2">
          <span aria-hidden="true" className="flex w-6 shrink-0 justify-center">
            <span className={mark} />
          </span>
          {name}
        </li>
      ))}
    </ul>
  );
}
