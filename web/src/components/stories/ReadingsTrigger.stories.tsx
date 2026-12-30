import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { Collapsible, CollapsibleContent } from "@alexgorbatchev/shadcn";
import { ReadingsTrigger } from "../ReadingsTrigger";

const meta: Meta<typeof ReadingsTrigger> = {
  component: ReadingsTrigger,
  title: "agent-runway-dashboard/components/ReadingsTrigger",
};

export default meta;

type Story = StoryObj<typeof ReadingsTrigger>;

const Default: Story = {
  args: { limitName: "Weekly limit" },
  render: (args) => (
    <Collapsible>
      <ReadingsTrigger {...args} />
      <CollapsibleContent>Weekly usage history</CollapsibleContent>
    </Collapsible>
  ),
  play: async ({ canvas, userEvent }) => {
    const trigger = canvas.getByRole("button", { name: "View readings for Weekly limit" });
    await userEvent.tab();
    await expect(trigger).toHaveFocus();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await userEvent.keyboard("{Enter}");
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    await expect(await canvas.findByText("Weekly usage history")).toBeVisible();
  },
};

export { Default as ReadingsTrigger };
