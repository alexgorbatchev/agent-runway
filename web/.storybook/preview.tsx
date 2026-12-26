import type { Preview } from "@storybook/react-vite";
import { DensityProvider, ThemeProvider } from "@alexgorbatchev/shadcn";
import "../src/styles.css";

const preview: Preview = {
  decorators: [
    (Story) => (
      <ThemeProvider defaultTheme="system" storageKey="agent-runway.theme">
        <DensityProvider density="comfortable" touchOnMobile>
          <Story />
        </DensityProvider>
      </ThemeProvider>
    ),
  ],
};

export default preview;
