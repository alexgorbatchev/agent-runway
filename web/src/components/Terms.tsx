import type { ReactElement } from "react";
import { DescriptionDetails, DescriptionList, DescriptionListItem, DescriptionTerm } from "@alexgorbatchev/shadcn";

export function Terms(): ReactElement {
  return (
    <footer data-testid="Terms">
      <DescriptionList orientation="aligned">
        <DescriptionListItem>
          <DescriptionTerm tone="default">Burn rate</DescriptionTerm>
          <DescriptionDetails>
            Share of the limit used per hour, averaged over the last day for weekly limits and the last hour for 5-hour
            limits.
          </DescriptionDetails>
        </DescriptionListItem>
        <DescriptionListItem>
          <DescriptionTerm tone="default">Sustainable rate</DescriptionTerm>
          <DescriptionDetails>The burn rate that would use up the limit exactly at its reset.</DescriptionDetails>
        </DescriptionListItem>
        <DescriptionListItem>
          <DescriptionTerm tone="default">Unused at reset</DescriptionTerm>
          <DescriptionDetails>
            Share of the limit left over when it resets, if the burn rate stays the same.
          </DescriptionDetails>
        </DescriptionListItem>
      </DescriptionList>
    </footer>
  );
}
