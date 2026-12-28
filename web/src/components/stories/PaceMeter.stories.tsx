import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { PaceMeter } from "../PaceMeter";

const meta: Meta<typeof PaceMeter> = { component: PaceMeter, title: "agent-runway-dashboard/components/PaceMeter" };

export default meta;

type Story = StoryObj<typeof PaceMeter>;

export const Ahead: Story = {
  args: {
    used: "78%",
    pace: { label: "11% ahead of pace", used_percent: 78, even_percent: 67, refill: "+78% in 2d 7h" },
  },
  play: async ({ canvas }) => {
    const meter = canvas.getByRole("meter", { name: "Used" });
    await expect(meter).toHaveAttribute("aria-valuetext", "78%, 11% ahead of pace");
    await expect(canvas.getByText("11% ahead of pace")).toBeVisible();
    await expect(canvas.getByRole("img", { name: "At reset" })).toBeVisible();
    await expect(canvas.getByText("+78% in 2d 7h")).toBeVisible();
  },
};

export const Under: Story = {
  args: { used: "30%", pace: { label: "68% under pace", used_percent: 30, even_percent: 98, refill: null } },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("meter", { name: "Used" })).toHaveAttribute("aria-valuenow", "30");
    await expect(canvas.getByText("68% under pace")).toBeVisible();
    await expect(canvas.queryByRole("img", { name: "At reset" })).toBeNull();
  },
};
