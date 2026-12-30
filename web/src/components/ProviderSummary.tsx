import type { ReactElement } from "react";
import { Card, CardDescription, CardFooter, CardHeader, CardTitle } from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";
import { ProviderName } from "./ProviderName";
import { StateLabel } from "./StateLabel";

export function ProviderSummary({ provider }: IProviderProps): ReactElement {
  const alert = provider.state === "runs_out" || provider.state === "exhausted";
  const status = (
    <StateLabel state={provider.state} size="base" weight="semibold" alert={alert} description={provider.before_reset}>
      {provider.headline}
    </StateLabel>
  );
  return (
    <Card aria-label={provider.name} data-testid="ProviderSummary">
      <CardHeader>
        <CardTitle>
          <ProviderName provider={provider} weight="medium" />
        </CardTitle>
        {provider.detail && <CardDescription>{provider.detail}</CardDescription>}
      </CardHeader>
      {alert ? status : <CardFooter>{status}</CardFooter>}
    </Card>
  );
}
