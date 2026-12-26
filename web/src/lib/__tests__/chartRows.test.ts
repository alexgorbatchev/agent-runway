import { expect, test } from "bun:test";
import { chartRows } from "../chartRows";

test("draws nothing without readings", () => {
  expect(chartRows({ starts_at: 0, resets_at: 100, points: [], projection: [100, 5] })).toEqual([]);
});

test("joins the estimate, the readings and the projection", () => {
  const rows = chartRows({
    starts_at: 0,
    resets_at: 100,
    points: [
      [10, 20],
      [20, 40],
    ],
    projection: [60, 100],
  });
  expect(rows.slice(0, 3)).toEqual([
    { at: 0, estimated: 0 },
    { at: 10, used: 20, estimated: 20 },
    { at: 20, used: 40, projected: 40 },
  ]);
  expect(rows).toHaveLength(43);
  expect(rows.at(-1)).toEqual({ at: 60, projected: 100 });
});

test("keeps one reading in both neighbouring lines", () => {
  const rows = chartRows({ starts_at: 0, resets_at: 100, points: [[10, 20]], projection: [100, 60] });
  expect(rows[1]).toEqual({ at: 10, used: 20, estimated: 20, projected: 20 });
});

test("estimates nothing when tracking covers the window", () => {
  const rows = chartRows({ starts_at: 10, resets_at: 100, points: [[10, 20]], projection: null });
  expect(rows).toEqual([{ at: 10, used: 20 }]);
});
