import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { NumberMark } from "../NumberMark";

const meta: Meta<typeof NumberMark> = { component: NumberMark, title: "agent-runway-dashboard/components/NumberMark" };

export default meta;

type Story = StoryObj<typeof NumberMark>;

const Default: Story = {
  args: { children: 2 },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("2")).toBeVisible();
  },
};

export { Default as NumberMark };
