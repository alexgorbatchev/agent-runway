import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { ReadingsTable } from "../ReadingsTable";
import { fixture_points } from "./fixtures";

const meta: Meta<typeof ReadingsTable> = {
  component: ReadingsTable,
  title: "agent-runway-dashboard/components/ReadingsTable",
};

export default meta;

type Story = StoryObj<typeof ReadingsTable>;

const Default: Story = {
  args: { points: fixture_points },
  play: async ({ canvas, userEvent }) => {
    await expect(canvas.queryByRole("table")).toBeNull();
    await userEvent.click(canvas.getByRole("button", { name: "View readings" }));
    await expect(await canvas.findByRole("table")).toBeVisible();
    // Every third of the 60 readings, newest first, below the header.
    const rows = canvas.getAllByRole("row");
    await expect(rows).toHaveLength(21);
    await expect(rows[1]).toHaveTextContent("79.0%");
  },
};

export { Default as ReadingsTable };
