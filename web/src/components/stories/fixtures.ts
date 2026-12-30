import { createDashboardStore } from "../../lib/createDashboardStore";
import type { IDashboard, IDashboardStore, ILimit, ILimitChart, IProvider, LoadDashboard, Reading } from "../../types";

const NOW = Math.floor(Date.now() / 1_000);
const HOUR = 3_600;
const DAY = 24 * HOUR;

export const fixture_points: Reading[] = Array.from({ length: 60 }, (_, index) => [
  NOW - (59 - index) * HOUR,
  20 + index,
]);

export const fixture_runningOut: ILimit = {
  id: "codex-weekly",
  name: "Weekly limit",
  state: "runs_out",
  outlook: "Runs out in 1d 8h",
  used: "79%",
  pace: { label: "8% ahead of pace", used_percent: 79, even_percent: 71.4, refill: "+79% in 2d" },
  burn_rate: "0.7%/h",
  sustainable_rate: "0.4%/h",
  unused_at_reset: null,
  runs_out_at: new Date((NOW + 32 * HOUR) * 1_000).toISOString(),
  resets_at: new Date((NOW + 2 * DAY) * 1_000).toISOString(),
  chart: {
    starts_at: NOW - 5 * DAY,
    resets_at: NOW + 2 * DAY,
    points: fixture_points,
    projection: [NOW + 32 * HOUR, 100],
  },
};

export const fixture_lasting: ILimit = {
  ...fixture_runningOut,
  state: "lasts",
  outlook: "Lasts until reset",
  unused_at_reset: "12%",
  runs_out_at: null,
};

export const fixture_firstReading: ILimitChart = {
  starts_at: NOW - HOUR,
  resets_at: NOW + 4 * HOUR,
  points: [[NOW, 4]],
  projection: null,
};

export const fixture_unused: ILimit = {
  id: "claude-fable-weekly",
  name: "Fable weekly limit",
  state: "lasts",
  outlook: "Not being used",
  used: "0%",
  pace: null,
  burn_rate: null,
  sustainable_rate: null,
  unused_at_reset: null,
  runs_out_at: null,
  resets_at: null,
  chart: null,
};

export const fixture_codex: IProvider = {
  id: "codex",
  name: "Codex",
  plan: "pro",
  checked_at: new Date(NOW * 1_000).toISOString(),
  state: "runs_out",
  headline: "Runs out in 1d 8h",
  detail: "Weekly limit, resets in 2d",
  before_reset: "16h before reset",
  notice: null,
  sign_in_url: null,
  limits: [fixture_runningOut, fixture_unused],
};

export const fixture_missing: IProvider = {
  id: "agy",
  name: "Antigravity",
  plan: null,
  checked_at: null,
  state: "unknown",
  headline: "No data",
  detail: "Antigravity is not installed here.",
  before_reset: null,
  notice: "Antigravity is not installed here.",
  sign_in_url: null,
  limits: [],
};

export const fixture_signedOut: IProvider = {
  ...fixture_missing,
  id: "claude",
  name: "Claude",
  detail: "Signed out.",
  notice: "Signed out.",
  sign_in_url: "https://hub.example/",
};

export const fixture_dashboard: IDashboard = {
  generated_at: new Date(NOW * 1_000).toISOString(),
  providers: [fixture_codex, fixture_signedOut, fixture_missing],
};

/** A store whose loads succeed or fail in this order, and whose later loads repeat the last one. */
export function factory_store(isReachable: boolean[]): IDashboardStore {
  let calls = 0;
  const load: LoadDashboard = async () => {
    const hasAnswer = isReachable[Math.min(calls, isReachable.length - 1)];
    calls += 1;
    if (!hasAnswer) throw new Error("offline");
    return fixture_dashboard;
  };
  return createDashboardStore(load, document);
}
