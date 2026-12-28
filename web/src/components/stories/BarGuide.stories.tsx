import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { BarGuide } from "../BarGuide";

const meta: Meta<typeof BarGuide> = { component: BarGuide, title: "agent-runway-dashboard/components/BarGuide" };

export default meta;

type Story = StoryObj<typeof BarGuide>;

const Default: Story = {
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("heading", { name: "How to read the bars", level: 2 })).toBeVisible();
    // The example is a picture: only its explanation is read out.
    await expect(canvas.queryByRole("meter")).toBeNull();
    await expect(canvas.getByText("30% under pace")).toBeVisible();
    for (const term of ["Even pace", "Pace", "At reset"]) {
      await expect(canvas.getByText(term)).toBeVisible();
    }
  },
};

export { Default as BarGuide };
