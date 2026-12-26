import type { ReactElement } from "react";
import { StatCard } from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";
import { StateLabel } from "./StateLabel";

export function ProviderSummary({ provider }: IProviderProps): ReactElement {
  return (
    <div data-testid="ProviderSummary">
      <StatCard
        label={provider.name}
        description={provider.detail}
        value={<StateLabel state={provider.state}>{provider.headline}</StateLabel>}
      />
    </div>
  );
}
