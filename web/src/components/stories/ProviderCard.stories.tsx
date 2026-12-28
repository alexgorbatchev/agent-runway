import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { ProviderCard } from "../ProviderCard";
import { fixture_codex, fixture_lasting, fixture_missing, fixture_signedOut } from "./fixtures";

const meta: Meta<typeof ProviderCard> = {
  component: ProviderCard,
  title: "agent-runway-dashboard/components/ProviderCard",
};

export default meta;

type Story = StoryObj<typeof ProviderCard>;

export const InUse: Story = {
  args: { provider: fixture_codex },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("heading", { name: "Codex", level: 2 })).toBeVisible();
    await expect(canvas.getByText("Runs out in 1d 8h")).toBeVisible();
    await expect(canvas.getByText("Plan: pro")).toBeVisible();
    await expect(canvas.getByText("just now")).toBeVisible();
    await expect(canvas.getAllByRole("article")).toHaveLength(2);
    await expect(canvas.queryByRole("alert")).toBeNull();
  },
};

export const Lasting: Story = {
  args: {
    provider: {
      ...fixture_codex,
      state: "lasts",
      headline: fixture_lasting.outlook,
      limits: [fixture_lasting],
    },
  },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("heading", { name: "Codex", level: 2 })).toBeVisible();
    await expect(canvas.getByText("Lasts until reset")).toBeVisible();
  },
};

export const NotInstalled: Story = {
  args: { provider: fixture_missing },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("alert")).toHaveTextContent("Antigravity is not installed here.");
    await expect(canvas.queryByRole("article")).toBeNull();
    await expect(canvas.queryByRole("link")).toBeNull();
  },
};

export const SignedOut: Story = {
  args: { provider: fixture_signedOut },
  play: async ({ canvas }) => {
    await expect(canvas.getByRole("alert")).toHaveTextContent("Signed out.");
    await expect(canvas.getByRole("link", { name: "Sign in to Claude" })).toHaveAttribute(
      "href",
      "https://hub.example/",
    );
  },
};
