import type { ReactElement } from "react";
import { Collapsible, Grid, GridItem, Stack, Text, UsageLimitPanel } from "@alexgorbatchev/shadcn";
import { formatMoment } from "../lib/dateUtils";
import { isInUse } from "../lib/limitUtils";
import type { ILimit } from "../types";
import { LimitChart } from "./LimitChart";
import { PaceMeter } from "./PaceMeter";
import { ReadingsTable } from "./ReadingsTable";
import { ReadingsTrigger } from "./ReadingsTrigger";
import { StateLabel } from "./StateLabel";

interface ILimitPanelProps {
  limit: ILimit;
  hasHeaderReadings?: boolean;
}

export function LimitPanel({ limit, hasHeaderReadings = false }: ILimitPanelProps): ReactElement {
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
  const readings = [
    { term: "Used", details: limit.pace ? null : limit.used },
    { term: "Burn rate", details: limit.burn_rate },
    { term: "Sustainable rate", details: limit.sustainable_rate },
    { term: "Unused at reset", details: limit.unused_at_reset },
    { term: "Runs out", details: limit.runs_out_at && formatMoment(Date.parse(limit.runs_out_at)) },
    { term: "Resets", details: limit.resets_at && formatMoment(Date.parse(limit.resets_at)) },
  ];
  const facts = readings.flatMap(({ term, details }) => (details ? [{ label: term, value: details }] : []));
  const chart = limit.chart && (
    <>
      <LimitChart
        chart={limit.chart}
        label={`${limit.name}: ${limit.used} used. ${limit.outlook}.`}
        willRunOut={limit.runs_out_at !== null}
      />
      <ReadingsTable points={limit.chart.points} />
    </>
  );
  return (
    <article aria-label={limit.name} data-testid="LimitPanel">
      <Grid columns={{ base: 1, lg: 3 }} gap="section">
        <UsageLimitPanel
          title={limit.name}
          status={
            <StateLabel state={limit.state} size="sm">
              {limit.outlook}
            </StateLabel>
          }
          meter={limit.pace && <PaceMeter pace={limit.pace} used={limit.used} />}
          facts={facts}
        />
        {chart && (
          <GridItem span={{ base: 1, lg: 2 }}>
            {hasHeaderReadings ? (
              chart
            ) : (
              <Collapsible>
                <Stack align="end">
                  <ReadingsTrigger limitName={limit.name} />
                </Stack>
                {chart}
              </Collapsible>
            )}
          </GridItem>
        )}
      </Grid>
    </article>
  );
}
