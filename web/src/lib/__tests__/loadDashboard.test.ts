import { afterEach, expect, spyOn, test } from "bun:test";
import { loadDashboard } from "../loadDashboard";

const request = spyOn(globalThis, "fetch");
afterEach(() => {
  request.mockReset();
});

test("returns the service's answer", async () => {
  const dashboard = { generated_at: "2026-01-01T00:00:00Z", providers: [] };
  request.mockResolvedValue(Response.json(dashboard));
  expect(await loadDashboard()).toEqual(dashboard);
  expect(request.mock.calls[0]?.[0]).toBe("/dashboard.json");
});

test("rejects an error response", async () => {
  request.mockResolvedValue(new Response(null, { status: 500 }));
  expect(loadDashboard()).rejects.toThrow("The service answered with status 500");
});
