import type { ReactElement } from "react";
import { TableIcon } from "lucide-react";
import { Button, CollapsibleTrigger, Text } from "@alexgorbatchev/shadcn";

interface IReadingsTriggerProps {
  limitName: string;
}

export function ReadingsTrigger({ limitName }: IReadingsTriggerProps): ReactElement {
  return (
    <CollapsibleTrigger
      render={<Button variant="ghost" size="inline" hitArea="large" />}
      aria-label={`View readings for ${limitName}`}
      data-testid="ReadingsTrigger"
    >
      <Text render={<span />} size="xs" tone="muted" iconLine="text" startEnhancer={<TableIcon aria-hidden="true" />}>
        View readings
      </Text>
    </CollapsibleTrigger>
  );
}
