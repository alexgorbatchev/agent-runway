import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { ProviderName } from "../ProviderName";
import { fixture_codex, fixture_missing } from "./fixtures";

const meta: Meta<typeof ProviderName> = {
  component: ProviderName,
  title: "agent-runway-dashboard/components/ProviderName",
};

export default meta;

type Story = StoryObj<typeof ProviderName>;

export const Branded: Story = {
  args: { provider: fixture_missing },
  play: async ({ canvas, canvasElement }) => {
    await expect(canvas.getByText("Antigravity")).toBeVisible();
    const logo = canvasElement.querySelector("img");
    await logo?.decode();
    await expect(logo).toBeVisible();
    await expect(logo).toHaveAttribute("alt", "");
  },
};

export const Unknown: Story = {
  args: { provider: { ...fixture_codex, id: "future-provider", name: "Future provider" } },
  play: async ({ canvas }) => {
    await expect(canvas.getByTestId("ProviderName")).toHaveTextContent("Future provider");
  },
};
