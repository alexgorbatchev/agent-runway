import { REQUEST_TIMEOUT_MS } from "../constants";
import type { IDashboard } from "../types";

export async function loadDashboard(): Promise<IDashboard> {
  const response = await fetch("/dashboard.json", { signal: AbortSignal.timeout(REQUEST_TIMEOUT_MS) });
  if (!response.ok) throw new Error(`The service answered with status ${response.status}`);
  return response.json();
}
