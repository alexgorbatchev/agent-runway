import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { ProviderSummary } from "../ProviderSummary";
import { fixture_codex } from "./fixtures";

const meta: Meta<typeof ProviderSummary> = {
  component: ProviderSummary,
  title: "agent-runway-dashboard/components/ProviderSummary",
};

export default meta;

type Story = StoryObj<typeof ProviderSummary>;

export const Forecast: Story = {
  args: { provider: fixture_codex },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Codex")).toBeVisible();
    await expect(canvas.getByRole("note")).toHaveTextContent("Runs out in 1d 8h");
    await expect(canvas.getByText("Weekly limit, resets in 2d")).toBeVisible();
  },
};

export const Exhausted: Story = {
  args: { provider: { ...fixture_codex, state: "exhausted", headline: "Used up" } },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("note")).toHaveTextContent("Used up");
  },
};
