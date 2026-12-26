import { expect, mock, test } from "bun:test";
import type { IDashboard, LoadDashboard } from "../../types";
import { createDashboardStore } from "../createDashboardStore";

class Page extends EventTarget {
  hidden = false;
}
const dashboard: IDashboard = { generated_at: "2026-01-01T00:00:00Z", providers: [] };
const settle = (): Promise<void> => Bun.sleep(0);

test("loads for the first subscriber and stops after the last", async () => {
  const load = mock<LoadDashboard>(async () => dashboard);
  const page = new Page();
  const store = createDashboardStore(load, page as unknown as Document, 5);
  const onChange = mock();
  const unsubscribe = store.subscribe(onChange);
  const unsubscribeSecond = store.subscribe(mock());
  await settle();
  expect(store.getSnapshot()).toEqual({ data: dashboard, error: undefined, isFetching: false });
  expect(onChange).toHaveBeenCalledTimes(2);

  await Bun.sleep(20);
  expect(load.mock.calls.length).toBeGreaterThan(1);
  unsubscribe();
  unsubscribeSecond();
  const calls = load.mock.calls.length;
  page.dispatchEvent(new Event("visibilitychange"));
  await Bun.sleep(20);
  expect(load).toHaveBeenCalledTimes(calls);
});

test("waits while the page is hidden and catches up when it is shown", async () => {
  const load = mock<LoadDashboard>(async () => dashboard);
  const page = new Page();
  const store = createDashboardStore(load, page as unknown as Document, 60_000);
  const unsubscribe = store.subscribe(mock());
  await settle();
  page.hidden = true;
  page.dispatchEvent(new Event("visibilitychange"));
  expect(load).toHaveBeenCalledTimes(1);
  page.hidden = false;
  page.dispatchEvent(new Event("visibilitychange"));
  expect(load).toHaveBeenCalledTimes(2);
  unsubscribe();
});

test("keeps the last figures when a refresh fails, and never overlaps requests", async () => {
  const failure = new Error("offline");
  const load = mock<LoadDashboard>().mockResolvedValueOnce(dashboard).mockRejectedValueOnce(failure);
  const store = createDashboardStore(load, new Page() as unknown as Document);
  await store.refetch();
  await Promise.all([store.refetch(), store.refetch()]);
  expect(store.getSnapshot()).toEqual({ data: dashboard, error: failure, isFetching: false });
  expect(load).toHaveBeenCalledTimes(2);
});
