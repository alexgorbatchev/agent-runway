import { expect, test } from "bun:test";
import { formatMoment, formatTick } from "../dateUtils";
import { timeTicks } from "../timeTicks";

const at = (day: number, hour: number, minute = 0): number => new Date(2026, 0, day, hour, minute).getTime() / 1_000;

test("marks local midnights in a window of days", () => {
  expect(timeTicks(at(5, 9), at(8, 9))).toEqual([at(6, 0), at(7, 0), at(8, 0)]);
});

test("marks full hours in a short window", () => {
  expect(timeTicks(at(5, 9, 20), at(5, 12, 20))).toEqual([at(5, 10), at(5, 11), at(5, 12)]);
});

test("spreads the marks of a long window", () => {
  expect(timeTicks(at(1, 0), at(31, 0))).toEqual([5, 9, 13, 17, 21, 25, 29].map((day) => at(day, 0)));
});

test("labels midnight with the day and other times with the hour", () => {
  const day = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric" });
  const hour = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });
  expect(formatTick(at(6, 0))).toBe(day.format(at(6, 0) * 1_000));
  expect(formatTick(at(6, 13))).toBe(hour.format(at(6, 13) * 1_000));
});

test("shows moments in the reader's time zone", () => {
  const moment = new Intl.DateTimeFormat(undefined, {
    weekday: "short",
    day: "numeric",
    month: "short",
    hour: "2-digit",
    minute: "2-digit",
  });
  expect(formatMoment(at(6, 13) * 1_000)).toBe(moment.format(at(6, 13) * 1_000));
});
