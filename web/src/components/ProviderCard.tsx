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
  RelativeTime,
  Separator,
  Stack,
  Text,
} from "@alexgorbatchev/shadcn";
import { isInUse } from "../lib/limitUtils";
import type { IProviderProps } from "../types";
import { LimitPanel } from "./LimitPanel";
import { ProviderName } from "./ProviderName";
import { StateLabel } from "./StateLabel";

export function ProviderCard({ provider }: IProviderProps): ReactElement {
  const active = provider.limits.filter(isInUse);
  const idle = provider.limits.filter((limit) => !isInUse(limit));
  const hasAlert = provider.state === "runs_out" || provider.state === "exhausted";
  return (
    <Card role="region" aria-label={provider.name} data-testid="ProviderCard">
      <CardHeader>
        <CardTitle size="lg" role="heading" aria-level={2}>
          <Stack direction="horizontal" align="baseline" gap="control" wrap>
            <ProviderName provider={provider} />
            {hasAlert && (
              <Text render={<span />} size="sm" weight="normal">
                <StateLabel state={provider.state}>{provider.headline}</StateLabel>
              </Text>
            )}
          </Stack>
        </CardTitle>
        {provider.plan && <CardDescription>Plan: {provider.plan}</CardDescription>}
        {provider.checked_at && (
          <CardAction>
            <CardDescription>
              Checked <RelativeTime value={provider.checked_at} />
            </CardDescription>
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
              <LimitPanel limit={limit} />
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
    </Card>
  );
}
