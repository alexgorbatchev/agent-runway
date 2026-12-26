import { createRoot } from "react-dom/client";
import { DensityProvider, ThemeProvider } from "@alexgorbatchev/shadcn";
import { DashboardApp } from "./components/DashboardApp";
import { createDashboardStore } from "./lib/createDashboardStore";
import { loadDashboard } from "./lib/loadDashboard";
import "./styles.css";

const root = document.getElementById("root");
if (!root) throw new Error("The page has no application root");
const store = createDashboardStore(loadDashboard, document);
createRoot(root).render(
  <ThemeProvider defaultTheme="system" storageKey="agent-runway.theme">
    <DensityProvider density="comfortable" touchOnMobile>
      <DashboardApp store={store} />
    </DensityProvider>
  </ThemeProvider>,
);
