import type { ReactElement } from "react";
import {
  DescriptionDetails,
  DescriptionList,
  DescriptionListItem,
  DescriptionTerm,
  Grid,
  GridItem,
  Heading,
  Stack,
  Text,
} from "@alexgorbatchev/shadcn";
import { formatMoment } from "../lib/dateUtils";
import { isInUse } from "../lib/limitUtils";
import type { ILimit } from "../types";
import { LimitChart } from "./LimitChart";
import { PaceMeter } from "./PaceMeter";
import { StateLabel } from "./StateLabel";

interface ILimitPanelProps {
  limit: ILimit;
}

export function LimitPanel({ limit }: ILimitPanelProps): ReactElement {
  if (!isInUse(limit)) {
    return (
      <article aria-label={limit.name} data-testid="LimitPanel">
        <Grid columns={{ base: 1, lg: 3 }} gap="section">
          <Stack direction="horizontal" gap="control" justify="between" wrap>
            <Text render={<h3 />} size="xs" tone="muted">
              {limit.name}
            </Text>
            <Text size="xs" tone="muted">
              {limit.outlook}
            </Text>
          </Stack>
        </Grid>
      </article>
    );
  }
  const facts = [
    { term: "Used", details: limit.pace ? null : limit.used },
    { term: "Burn rate", details: limit.burn_rate },
    { term: "Sustainable rate", details: limit.sustainable_rate },
    { term: "Unused at reset", details: limit.unused_at_reset },
    { term: "Runs out", details: limit.runs_out_at && formatMoment(Date.parse(limit.runs_out_at)) },
    { term: "Resets", details: limit.resets_at && formatMoment(Date.parse(limit.resets_at)) },
  ].filter(({ details }) => details);
  return (
    <article aria-label={limit.name} data-testid="LimitPanel">
      <Grid columns={{ base: 1, lg: 3 }} gap="section">
        <Stack gap="control">
          <Heading level={3} size="base">
            {limit.name}
          </Heading>
          <StateLabel state={limit.state}>{limit.outlook}</StateLabel>
          {limit.pace && <PaceMeter pace={limit.pace} used={limit.used} />}
          <DescriptionList orientation="horizontal">
            {facts.map(({ term, details }) => (
              <DescriptionListItem key={term}>
                <DescriptionTerm>{term}</DescriptionTerm>
                <DescriptionDetails>{details}</DescriptionDetails>
              </DescriptionListItem>
            ))}
          </DescriptionList>
        </Stack>
        {limit.chart && (
          <GridItem span={{ base: 1, lg: 2 }}>
            <LimitChart
              chart={limit.chart}
              label={`${limit.name}: ${limit.used} used. ${limit.outlook}.`}
              willRunOut={limit.runs_out_at !== null}
            />
          </GridItem>
        )}
      </Grid>
    </article>
  );
}
