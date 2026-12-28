import type { Meta, StoryObj } from "storybook-react-rsbuild";
import { expect } from "storybook/test";
import { DashboardApp } from "../DashboardApp";
import { factory_store } from "./fixtures";

const meta: Meta<typeof DashboardApp> = {
  component: DashboardApp,
  title: "agent-runway-dashboard/components/DashboardApp",
};

export default meta;

type Story = StoryObj<typeof DashboardApp>;

export const Populated: Story = {
  args: { store: factory_store([true]) },
  play: async ({ canvas, canvasElement, userEvent }) => {
    await expect(await canvas.findByRole("region", { name: "Codex" })).toBeVisible();
    await expect(canvas.getByRole("region", { name: "Antigravity" })).toBeVisible();
    await expect(canvas.getAllByTestId("OpenAILogo")).toHaveLength(2);
    await expect(canvas.getAllByTestId("ClaudeLogo")).toHaveLength(2);
    await expect(canvasElement.querySelectorAll('[data-testid="ProviderName"] img')).toHaveLength(2);
    await expect(canvas.getByRole("list", { name: "Chart legend" })).toBeVisible();
    await expect(canvas.getByRole("region", { name: "How to read the bars" })).toBeVisible();
    await expect(canvas.getByRole("link", { name: "View as JSON" })).toHaveAttribute("href", "/api/v1/usage");
    await userEvent.click(canvas.getByRole("button", { name: "Dark theme" }));
    await expect(document.documentElement).toHaveAttribute("data-theme", "dark");
    await userEvent.click(canvas.getByRole("button", { name: "System theme" }));
  },
};

export const Unreachable: Story = {
  args: {
    store: factory_store([false, true]),
  },
  play: async ({ canvas, userEvent }) => {
    await expect(await canvas.findByRole("alert")).toHaveTextContent("The service is not responding.");
    await userEvent.click(canvas.getByRole("button", { name: /retry|try again/i }));
    await expect(await canvas.findByRole("region", { name: "Codex" })).toBeVisible();
    await expect(canvas.queryByText("The service is not responding.")).toBeNull();
  },
};

export const LostConnection: Story = {
  args: {
    store: factory_store([true, false]),
  },
  play: async ({ args, canvas }) => {
    await canvas.findByRole("region", { name: "Codex" });
    await args.store.refetch();
    await expect(
      await canvas.findByText("The service is not responding. These figures are from the last update."),
    ).toBeVisible();
    await expect(canvas.getByRole("region", { name: "Codex" })).toBeVisible();
  },
};
