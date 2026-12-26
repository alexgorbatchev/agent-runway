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
} from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";
import { LimitPanel } from "./LimitPanel";

export function ProviderCard({ provider }: IProviderProps): ReactElement {
  return (
    <Card role="region" aria-label={provider.name} data-testid="ProviderCard">
      <CardHeader>
        <CardTitle size="lg" role="heading" aria-level={2}>
          {provider.name}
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
          {provider.limits.map((limit, index) => (
            <Stack key={limit.id} gap="panel">
              {index > 0 && <Separator />}
              <LimitPanel limit={limit} />
            </Stack>
          ))}
        </Stack>
      </CardContent>
    </Card>
  );
}
