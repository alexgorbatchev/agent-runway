import type { ReactElement } from "react";
import { HarnessName, Text, type TextSize, type TextWeight } from "@alexgorbatchev/shadcn";
import type { IProviderProps } from "../types";

interface IProviderNameProps extends IProviderProps {
  size?: TextSize;
  weight?: TextWeight;
}

export function ProviderName({ provider, size, weight }: IProviderNameProps): ReactElement {
  const kind = provider.id === "agy" ? "antigravity" : provider.id;
  return (
    <span data-testid="ProviderName">
      {kind === "codex" || kind === "claude" || kind === "antigravity" ? (
        <HarnessName kind={kind} size={size} weight={weight}>
          {provider.name}
        </HarnessName>
      ) : (
        <Text render={<span />} size={size} weight={weight}>
          {provider.name}
        </Text>
      )}
    </span>
  );
}
