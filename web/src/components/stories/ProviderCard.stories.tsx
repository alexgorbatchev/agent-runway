import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect, within } from "storybook/test";
import { ProviderCard } from "../ProviderCard";
import { fixture_codex, fixture_firstReading, fixture_lasting, fixture_missing, fixture_signedOut } from "./fixtures";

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

export const MultipleCharts: Story = {
  args: {
    provider: {
      ...fixture_codex,
      limits: [
        fixture_lasting,
        { ...fixture_lasting, id: "codex-5h", name: "5-hour limit", chart: fixture_firstReading },
      ],
    },
  },
  play: async ({ canvas, userEvent }) => {
    const weekly = within(canvas.getByRole("article", { name: "Weekly limit" }));
    const short = within(canvas.getByRole("article", { name: "5-hour limit" }));
    await expect(weekly.queryByRole("button", { name: /view readings/i })).toBeNull();
    const headerTrigger = canvas.getByRole("button", { name: "View readings for Weekly limit" });
    const shortTrigger = short.getByRole("button", { name: "View readings for 5-hour limit" });
    await userEvent.click(headerTrigger);
    await expect(await weekly.findByRole("table")).toHaveTextContent("79.0%");
    await expect(short.queryByRole("table")).toBeNull();
    await userEvent.click(shortTrigger);
    await expect(await short.findByRole("table")).toHaveTextContent("4.0%");
    await expect(headerTrigger).toHaveAttribute("aria-expanded", "true");
    await userEvent.click(headerTrigger);
    await expect(headerTrigger).toHaveAttribute("aria-expanded", "false");
    await expect(short.getByRole("table")).toBeVisible();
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
