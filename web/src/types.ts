export type State = "exhausted" | "runs_out" | "lasts" | "unknown";

/** Unix seconds and percent used. */
export type Reading = [at: number, used: number];

/** The answer of `/dashboard.json`. The service decides every figure and all wording in it. */
export interface IDashboard {
  generated_at: string;
  providers: IProvider[];
}

export interface IProvider {
  id: string;
  name: string;
  plan: string | null;
  checked_at: string | null;
  state: State;
  headline: string;
  detail: string;
  before_reset: string | null;
  notice: string | null;
  sign_in_url: string | null;
  limits: ILimit[];
}

export interface ILimit {
  id: string;
  name: string;
  state: State;
  outlook: string;
  used: string;
  pace: IPace | null;
  burn_rate: string | null;
  sustainable_rate: string | null;
  unused_at_reset: string | null;
  runs_out_at: string | null;
  resets_at: string | null;
  chart: ILimitChart | null;
}

/** Percent of the limit: used so far, and what even use since the last reset would have reached. */
export interface IPace {
  label: string;
  used_percent: number;
  even_percent: number;
  refill: string | null;
}

export interface ILimitChart {
  starts_at: number;
  resets_at: number;
  points: Reading[];
  projection: Reading | null;
}

export interface IChartRow {
  at: number;
  used?: number;
  estimated?: number;
  projected?: number;
}

export type LoadDashboard = () => Promise<IDashboard>;

export interface IDashboardSnapshot {
  data: IDashboard | undefined;
  error: unknown;
  isFetching: boolean;
}

export type VisibilitySource = Pick<Document, "hidden" | "addEventListener" | "removeEventListener">;

export type Listener = () => void;

export interface IDashboardStore {
  getSnapshot: () => IDashboardSnapshot;
  subscribe: (onChange: Listener) => Listener;
  refetch: () => Promise<void>;
}

export interface IProviderProps {
  provider: IProvider;
}
