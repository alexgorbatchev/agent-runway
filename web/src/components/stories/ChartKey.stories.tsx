import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { ChartKey } from "../ChartKey";

const meta: Meta<typeof ChartKey> = { component: ChartKey, title: "agent-runway-dashboard/components/ChartKey" };

export default meta;

type Story = StoryObj<typeof ChartKey>;

const Default: Story = {
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("list", { name: "Chart legend" })).toBeVisible();
    await expect(canvas.getAllByRole("listitem")).toHaveLength(6);
  },
};

export { Default as ChartKey };
