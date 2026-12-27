import type { ReactElement } from "react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";
import { ProviderName } from "./ProviderName";
import { StateLabel } from "./StateLabel";

export function ProviderSummary({ provider }: IProviderProps): ReactElement {
  return (
    <Card aria-label={provider.name} data-testid="ProviderSummary">
      <CardHeader>
        <CardTitle>
          <ProviderName provider={provider} weight="medium" />
        </CardTitle>
        {provider.detail && <CardDescription>{provider.detail}</CardDescription>}
      </CardHeader>
      <CardContent>
        <StateLabel state={provider.state} size="base" weight="semibold" alert>
          {provider.headline}
        </StateLabel>
      </CardContent>
    </Card>
  );
}
