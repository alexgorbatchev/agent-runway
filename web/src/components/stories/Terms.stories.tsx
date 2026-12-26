import type { Meta, StoryObj } from "@storybook/react-vite";
import { expect } from "storybook/test";
import { Terms } from "../Terms";
import { fixture_codex, fixture_missing } from "./fixtures";

const meta: Meta<typeof Terms> = { component: Terms, title: "agent-runway-dashboard/components/Terms" };

export default meta;

type Story = StoryObj<typeof Terms>;

const Default: Story = {
  args: { providers: [fixture_codex, fixture_missing] },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Limits as reported by Codex and Antigravity.")).toBeVisible();
    await expect(canvas.getByRole("link", { name: "View as JSON" })).toHaveAttribute("href", "/api/v1/usage");
  },
};

export { Default as Terms };
