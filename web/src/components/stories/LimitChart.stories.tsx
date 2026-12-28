import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { LimitChart } from "../LimitChart";
import { fixture_firstReading, fixture_runningOut } from "./fixtures";

const meta: Meta<typeof LimitChart> = { component: LimitChart, title: "agent-runway-dashboard/components/LimitChart" };

export default meta;

type Story = StoryObj<typeof LimitChart>;

export const RunningOut: Story = {
  args: { chart: fixture_runningOut.chart ?? undefined, label: "Weekly limit: 79% used.", willRunOut: true },
  play: async ({ canvas, userEvent }) => {
    const chart = await canvas.findByRole("application");
    await expect(canvas.getByText("50%")).toBeVisible();
    await userEvent.tab();
    await expect(chart).toHaveFocus();
    await expect(await canvas.findByText("Estimated")).toBeVisible();
    await userEvent.keyboard("{ArrowRight}{ArrowRight}");
    await expect(await canvas.findByText("21.0%")).toBeVisible();
  },
};

export const FirstReading: Story = {
  args: { chart: fixture_firstReading, label: "5-hour limit: 4% used.", willRunOut: false },
  play: async ({ canvas }) => {
    await expect(await canvas.findByText("100%")).toBeVisible();
    await expect(canvas.getByRole("group", { name: "5-hour limit: 4% used." })).toBeVisible();
  },
};
