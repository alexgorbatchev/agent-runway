import type { ReactElement } from "react";
import { TriangleAlertIcon } from "lucide-react";
import {
  Alert,
  AlertActions,
  AlertDescription,
  ButtonLink,
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Collapsible,
  RelativeTime,
  Separator,
  Stack,
  Text,
} from "@alexgorbatchev/shadcn";
import { isInUse } from "../lib/limitUtils";
import type { IProviderProps } from "../types";
import { LimitPanel } from "./LimitPanel";
import { ProviderName } from "./ProviderName";
import { ReadingsTrigger } from "./ReadingsTrigger";

export function ProviderCard({ provider }: IProviderProps): ReactElement {
  const active = provider.limits.filter(isInUse);
  const idle = provider.limits.filter((limit) => !isInUse(limit));
  const firstChart = active.find(({ chart }) => chart);
  return (
    <Collapsible
      key={firstChart?.id}
      render={<Card role="region" aria-label={provider.name} data-testid="ProviderCard" />}
    >
      <CardHeader wrap={Boolean(firstChart)}>
        <CardTitle size="lg" role="heading" aria-level={2}>
          <ProviderName provider={provider} size="lg" weight="semibold" />
        </CardTitle>
        {provider.plan && <CardDescription>Plan: {provider.plan}</CardDescription>}
        {(firstChart || provider.checked_at) && (
          <CardAction>
            <Stack direction="horizontal" align="baseline" justify="end" gap="panel" wrap>
              {firstChart && <ReadingsTrigger limitName={firstChart.name} />}
              {provider.checked_at && (
                <Text size="xs" tone="muted">
                  Checked <RelativeTime value={provider.checked_at} />
                </Text>
              )}
            </Stack>
          </CardAction>
        )}
      </CardHeader>
      <CardContent>
        <Stack gap="panel">
          {provider.notice && (
            <Alert variant="warning">
              <TriangleAlertIcon aria-hidden="true" />
              <AlertDescription>{provider.notice}</AlertDescription>
              {provider.sign_in_url && (
                <AlertActions>
                  <ButtonLink href={provider.sign_in_url} variant="outline">
                    Sign in to {provider.name}
                  </ButtonLink>
                </AlertActions>
              )}
            </Alert>
          )}
          {active.map((limit, index) => (
            <Stack key={limit.id} gap="panel">
              {index > 0 && <Separator />}
              <LimitPanel limit={limit} hasHeaderReadings={limit.id === firstChart?.id} />
            </Stack>
          ))}
          {active.length > 0 && idle.length > 0 && <Separator />}
          {idle.length > 0 && (
            <Stack gap="control">
              {idle.map((limit) => (
                <LimitPanel key={limit.id} limit={limit} />
              ))}
            </Stack>
          )}
        </Stack>
      </CardContent>
    </Collapsible>
  );
}
