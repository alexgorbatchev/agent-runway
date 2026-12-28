import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { LimitPanel } from "../LimitPanel";
import { fixture_lasting, fixture_runningOut, fixture_unused } from "./fixtures";

const meta: Meta<typeof LimitPanel> = { component: LimitPanel, title: "agent-runway-dashboard/components/LimitPanel" };

export default meta;

type Story = StoryObj<typeof LimitPanel>;

export const RunningOut: Story = {
  args: { limit: fixture_runningOut },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Runs out in 1d 8h")).toBeVisible();
    await expect(canvas.getByRole("meter", { name: "Used" })).toHaveAttribute("aria-valuenow", "79");
    await expect(canvas.getByText("8% ahead of pace")).toBeVisible();
    await expect(canvas.getByText("Sustainable rate")).toBeVisible();
    await expect(canvas.getByText("0.4%/h")).toBeVisible();
    await expect(canvas.queryByText("Unused at reset")).toBeNull();
    await expect(canvas.getByRole("group", { name: "Weekly limit: 79% used. Runs out in 1d 8h." })).toBeVisible();
  },
};

export const Lasting: Story = {
  args: { limit: fixture_lasting },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Lasts until reset")).toBeVisible();
    await expect(canvas.getByText("Unused at reset")).toBeVisible();
    await expect(canvas.getByText("12%")).toBeVisible();
    await expect(canvas.queryByText("Runs out")).toBeNull();
  },
};

export const Unused: Story = {
  args: { limit: fixture_unused },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Not being used")).toBeVisible();
    await expect(canvas.getByRole("heading", { name: "Fable weekly limit", level: 3 })).toBeVisible();
    await expect(canvas.queryByRole("meter")).toBeNull();
    await expect(canvas.queryByText("Burn rate")).toBeNull();
    await expect(canvas.queryByRole("group")).toBeNull();
  },
};
