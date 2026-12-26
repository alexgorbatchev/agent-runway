const HOUR = 3_600;
const DAY = 24 * HOUR;
const MAX_TICKS = 8;

/** Local midnights for a window of days, or full hours for a shorter one, in Unix seconds. */
export function timeTicks(startsAt: number, endsAt: number): number[] {
  const isDaily = endsAt - startsAt > 2 * DAY;
  const step = Math.ceil((endsAt - startsAt) / (isDaily ? DAY : HOUR) / MAX_TICKS);
  const tick = new Date(startsAt * 1_000);
  tick.setMinutes(0, 0, 0);
  if (isDaily) tick.setHours(0);
  const ticks: number[] = [];
  while (tick.getTime() < endsAt * 1_000) {
    if (tick.getTime() > startsAt * 1_000) ticks.push(tick.getTime() / 1_000);
    // Calendar steps stay on midnight when the clocks change.
    if (isDaily) tick.setDate(tick.getDate() + step);
    else tick.setHours(tick.getHours() + step);
  }
  return ticks;
}
