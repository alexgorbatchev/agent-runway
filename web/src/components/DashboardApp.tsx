import { useSyncExternalStore, type ReactElement } from "react";
import { BracesIcon } from "lucide-react";
import { ButtonLink, Container, Grid, LoadState, PageHeader, Stack, ThemeToggle } from "@alexgorbatchev/shadcn";
import type { IDashboardStore } from "../types";
import { BarGuide } from "./BarGuide";
import { ChartKey } from "./ChartKey";
import { ProviderCard } from "./ProviderCard";
import { ProviderSummary } from "./ProviderSummary";
import { Terms } from "./Terms";

interface IDashboardAppProps {
  store: IDashboardStore;
}

export function DashboardApp({ store }: IDashboardAppProps): ReactElement {
  const snapshot = useSyncExternalStore(store.subscribe, store.getSnapshot);
  return (
    <Container width="xl" padding="panel" data-testid="DashboardApp">
      <Stack gap="section">
        <PageHeader
          title="Agent Runway"
          description="When your coding agents run out of usage at the current burn rate"
          actions={
            <Stack direction="horizontal" gap="control" align="center">
              <ButtonLink
                variant="outline"
                size="icon"
                href="/api/v1/usage"
                aria-label="View as JSON"
                title="View as JSON"
              >
                <BracesIcon aria-hidden="true" />
              </ButtonLink>
              <ThemeToggle spacing={0} />
            </Stack>
          }
        />
        <LoadState
          state={{ ...snapshot, refetch: store.refetch }}
          label="usage limits"
          describeError={() =>
            snapshot.data
              ? "The service is not responding. These figures are from the last update."
              : "The service is not responding."
          }
        >
          {({ providers }) => (
            <Stack gap="section" render={<main />}>
              <Grid columns={{ base: 1, md: 3 }} gap="panel" render={<section aria-label="Summary" />}>
                {providers.map((provider) => (
                  <ProviderSummary key={provider.id} provider={provider} />
                ))}
              </Grid>
              {providers.map((provider) => (
                <ProviderCard key={provider.id} provider={provider} />
              ))}
              {providers.some(({ limits }) => limits.some(({ pace }) => pace)) && <BarGuide />}
              {providers.some(({ limits }) => limits.some(({ chart }) => chart)) && <ChartKey />}
              <Terms />
            </Stack>
          )}
        </LoadState>
      </Stack>
    </Container>
  );
}
