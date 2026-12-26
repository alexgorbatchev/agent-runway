import type { Meta, StoryObj } from "@storybook/react-vite";
import { expect } from "storybook/test";
import { ProviderSummary } from "../ProviderSummary";
import { fixture_codex } from "./fixtures";

const meta: Meta<typeof ProviderSummary> = {
  component: ProviderSummary,
  title: "agent-runway-dashboard/components/ProviderSummary",
};

export default meta;

type Story = StoryObj<typeof ProviderSummary>;

const Default: Story = {
  args: { provider: fixture_codex },
  play: async ({ canvas }) => {
    await expect(canvas.getByText("Codex")).toBeVisible();
    await expect(canvas.getByText("Runs out in 1d 8h")).toBeVisible();
    await expect(canvas.getByText("Weekly limit, resets in 2d")).toBeVisible();
  },
};

export { Default as ProviderSummary };
