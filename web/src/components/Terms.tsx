import type { ReactElement } from "react";
import {
  ButtonLink,
  DescriptionDetails,
  DescriptionList,
  DescriptionListItem,
  DescriptionTerm,
  Stack,
  Text,
} from "@alexgorbatchev/shadcn";
import { BracesIcon } from "lucide-react";
import type { IProvider } from "../types";

interface ITermsProps {
  providers: IProvider[];
}

const NAMES = new Intl.ListFormat("en");

export function Terms({ providers }: ITermsProps): ReactElement {
  return (
    <footer data-testid="Terms">
      <Stack gap="control">
        <DescriptionList orientation="aligned">
          <DescriptionListItem>
            <DescriptionTerm tone="default">Pace</DescriptionTerm>
            <DescriptionDetails>
              Share of the limit used beyond or below even use since the last reset. The mark on the bar shows where
              even use would be.
            </DescriptionDetails>
          </DescriptionListItem>
          <DescriptionListItem>
            <DescriptionTerm tone="default">At reset</DescriptionTerm>
            <DescriptionDetails>
              The figure with a plus sign is the share of the limit that the next reset gives back.
            </DescriptionDetails>
          </DescriptionListItem>
          <DescriptionListItem>
            <DescriptionTerm tone="default">Burn rate</DescriptionTerm>
            <DescriptionDetails>
              Share of the limit used per hour, averaged over the last day for weekly limits and the last hour for
              5-hour limits.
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
        <Text tone="muted" size="sm">
          Limits as reported by {NAMES.format(providers.map(({ name }) => name))}.
        </Text>
        <Stack direction="horizontal">
          <ButtonLink variant="outline" size="sm" href="/api/v1/usage">
            <BracesIcon aria-hidden="true" data-icon="inline-start" />
            View as JSON
          </ButtonLink>
        </Stack>
      </Stack>
    </footer>
  );
}
