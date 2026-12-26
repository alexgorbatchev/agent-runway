import { REFRESH_MS } from "../constants";
import type { IDashboardSnapshot, IDashboardStore, Listener, LoadDashboard, VisibilitySource } from "../types";

/** Keeps the figures current while someone is looking: on a timer, and when the page becomes visible again. */
export function createDashboardStore(
  load: LoadDashboard,
  page: VisibilitySource,
  refreshMs: number = REFRESH_MS,
): IDashboardStore {
  let snapshot: IDashboardSnapshot = { data: undefined, error: undefined, isFetching: false };
  const listeners = new Set<Listener>();
  let timer: ReturnType<typeof setInterval> | undefined;

  const update = (change: Partial<IDashboardSnapshot>): void => {
    snapshot = { ...snapshot, ...change };
    for (const listener of listeners) listener();
  };
  const refetch = async (): Promise<void> => {
    if (snapshot.isFetching) return;
    update({ isFetching: true });
    try {
      update({ data: await load(), error: undefined, isFetching: false });
    } catch (error) {
      update({ error, isFetching: false });
    }
  };
  const refreshIfVisible = (): void => {
    if (!page.hidden) void refetch();
  };

  return {
    getSnapshot: () => snapshot,
    refetch,
    subscribe(onChange) {
      listeners.add(onChange);
      if (listeners.size === 1) {
        timer = setInterval(refreshIfVisible, refreshMs);
        page.addEventListener("visibilitychange", refreshIfVisible);
        void refetch();
      }
      return () => {
        listeners.delete(onChange);
        if (listeners.size > 0) return;
        clearInterval(timer);
        page.removeEventListener("visibilitychange", refreshIfVisible);
      };
    },
  };
}
