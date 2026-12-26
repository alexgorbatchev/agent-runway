const MOMENT = new Intl.DateTimeFormat(undefined, {
  weekday: "short",
  day: "numeric",
  month: "short",
  hour: "2-digit",
  minute: "2-digit",
});
const DATE = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric" });
const HOUR = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });

/** Day and time in the reader's own time zone. */
export function formatMoment(milliseconds: number): string {
  return MOMENT.format(milliseconds);
}

/** An axis label: the day at midnight, the time otherwise. */
export function formatTick(seconds: number): string {
  const date = new Date(seconds * 1_000);
  return (date.getHours() === 0 && date.getMinutes() === 0 ? DATE : HOUR).format(date);
}
