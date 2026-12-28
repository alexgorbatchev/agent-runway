import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { StateLabel } from "../StateLabel";

const meta: Meta<typeof StateLabel> = { component: StateLabel, title: "agent-runway-dashboard/components/StateLabel" };

export default meta;

type Story = StoryObj<typeof StateLabel>;

export const RunsOut: Story = {
  args: { state: "runs_out", children: "Runs out in 1d 8h" },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Runs out in 1d 8h")).toBeVisible();
  },
};

export const Exhausted: Story = {
  args: { state: "exhausted", children: "Used up" },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Used up")).toBeVisible();
  },
};

export const Lasts: Story = {
  args: { state: "lasts", children: "Lasts until reset" },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Lasts until reset")).toBeVisible();
  },
};

export const Unknown: Story = {
  args: { state: "unknown", children: "Measuring" },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Measuring")).toBeVisible();
  },
};
