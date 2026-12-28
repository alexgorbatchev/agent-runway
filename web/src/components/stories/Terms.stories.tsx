import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { Terms } from "../Terms";

const meta: Meta<typeof Terms> = { component: Terms, title: "agent-runway-dashboard/components/Terms" };

export default meta;

type Story = StoryObj<typeof Terms>;

const Default: Story = {
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Burn rate")).toBeVisible();
    await expect(canvas.getByText("Sustainable rate")).toBeVisible();
    await expect(canvas.getByText("Unused at reset")).toBeVisible();
  },
};

export { Default as Terms };
