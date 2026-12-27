import type { ReactElement } from "react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";
import { ProviderName } from "./ProviderName";
import { StateLabel } from "./StateLabel";

export function ProviderSummary({ provider }: IProviderProps): ReactElement {
  return (
    <div data-testid="ProviderSummary">
      <Card aria-label={provider.name}>
        <CardHeader>
          <CardTitle>
            <ProviderName provider={provider} />
          </CardTitle>
          {provider.detail && <CardDescription>{provider.detail}</CardDescription>}
        </CardHeader>
        <CardContent>
          <div className="text-2xl font-semibold wrap-break-word tabular-nums">
            <StateLabel state={provider.state}>{provider.headline}</StateLabel>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
