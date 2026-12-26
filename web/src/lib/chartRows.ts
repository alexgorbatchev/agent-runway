import type { IChartRow, ILimitChart, Reading } from "../types";

const PROJECTION_STEPS = 40;

/** One row per point the reader can inspect. Neighbouring lines share the row where they meet. */
export function chartRows(chart: ILimitChart): IChartRow[] {
  const first = chart.points.at(0);
  const last = chart.points.at(-1);
  if (!first || !last) return [];
  const rows: IChartRow[] = chart.points.map(([at, used]) => ({ at, used }));
  if (first[0] > chart.starts_at) {
    rows[0] = { ...rows[0], at: first[0], estimated: first[1] };
    rows.unshift({ at: chart.starts_at, estimated: 0 });
  }
  if (chart.projection) {
    rows.push({ ...rows.pop(), at: last[0], projected: last[1] }, ...projectedRows(last, chart.projection));
  }
  return rows;
}

function projectedRows([fromAt, fromUsed]: Reading, [toAt, toUsed]: Reading): IChartRow[] {
  return Array.from({ length: PROJECTION_STEPS }, (_, index) => {
    const share = (index + 1) / PROJECTION_STEPS;
    return { at: fromAt + (toAt - fromAt) * share, projected: fromUsed + (toUsed - fromUsed) * share };
  });
}
