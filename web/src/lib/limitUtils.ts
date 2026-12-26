import type { ILimit } from "../types";

/** The service leaves the burn rate out for a limit nobody is using. */
export function isInUse(limit: ILimit): boolean {
  return limit.burn_rate !== null;
}
