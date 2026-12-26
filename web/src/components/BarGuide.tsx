import type { ReactElement } from "react";
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  DescriptionDetails,
  DescriptionList,
  DescriptionListItem,
  DescriptionTerm,
  Grid,
  GridItem,
} from "@alexgorbatchev/shadcn";
import type { IPace } from "../types";
import { NumberMark } from "./NumberMark";
import { PaceMeter } from "./PaceMeter";

const EXAMPLE: IPace = {
  label: "30% under pace",
  used_percent: 40,
  even_percent: 70,
  refill: "+40% in 2d 2h",
};
const SPANS = [
  { number: 1, start: 0, end: EXAMPLE.used_percent },
  { number: 3, start: EXAMPLE.used_percent, end: EXAMPLE.even_percent },
];
/** The texts under the bar, as wide as their characters; the first has an icon before it. */
const CAPTIONS = [
  { number: 4, box: "w-[calc(13ch+1.25rem)] justify-start" },
  { number: 3, box: "w-[14ch] justify-end" },
];
const PARTS = [
  { term: "Used", details: "The filled part of the bar: 40% of this limit is gone." },
  {
    term: "Even pace",
    details:
      "The mark shows where the bar would end if you had spread your use evenly. It moves with time: 0% right after a reset, 100% at the next one.",
  },
  {
    term: "Pace",
    details:
      "The gap between the end of the bar and the mark. Ideally the bar keeps up with the mark, so both reach 100% at the reset and nothing goes unused. A bar short of the mark is under pace, with room to use more. A bar past the mark is ahead of pace: at that average, the limit runs out before it resets.",
  },
  { term: "At reset", details: "What the next reset gives back, and when: here 40% in 2 days and 2 hours." },
];

/** An example of the bar with its parts numbered and explained. */
export function BarGuide(): ReactElement {
  return (
    <Card role="region" aria-label="How to read the bars" data-testid="BarGuide">
      <CardHeader>
        <CardTitle role="heading" aria-level={2}>
          <strong>How to read the bars</strong>
        </CardTitle>
      </CardHeader>
      <CardContent>
        <Grid columns={{ base: 1, lg: 3 }} gap="section">
          <div aria-hidden="true" data-testid="BarGuide--example" className="relative pt-12">
            <div
              className="absolute top-0 flex h-19 -translate-x-1/2 flex-col items-center"
              style={{ left: `${EXAMPLE.even_percent}%` }}
            >
              <NumberMark>{2}</NumberMark>
              <span className="grow border-l border-dashed border-muted-foreground" />
            </div>
            {/* Ends behind the bar, which is drawn over it. */}
            <span
              className="absolute top-7.5 h-11.25 border-l border-muted-foreground"
              style={{ left: `${EXAMPLE.used_percent}%` }}
            />
            {SPANS.map(({ number, start, end }) => (
              <div
                key={number}
                className="absolute top-6 flex h-5 items-center"
                style={{ left: `${start}%`, width: `${end - start}%` }}
              >
                <span className="h-2 border-l border-muted-foreground" />
                <span className="grow border-t border-muted-foreground" />
                <NumberMark>{number}</NumberMark>
                <span className="grow border-t border-muted-foreground" />
              </div>
            ))}
            <PaceMeter pace={EXAMPLE} used="40%" />
            <div className="flex justify-between pt-1 text-sm">
              {CAPTIONS.map(({ number, box }) => (
                <div key={number} className={`flex border-t border-dashed border-muted-foreground ${box}`}>
                  <span className="flex flex-col items-center">
                    <span className="h-2 border-l border-dashed border-muted-foreground" />
                    <NumberMark>{number}</NumberMark>
                  </span>
                </div>
              ))}
            </div>
          </div>
          <GridItem span={{ base: 1, lg: 2 }}>
            <DescriptionList orientation="aligned">
              {PARTS.map(({ term, details }, index) => (
                <DescriptionListItem key={term}>
                  <DescriptionTerm tone="default">
                    <span className="-my-1 flex items-center gap-2">
                      <NumberMark>{index + 1}</NumberMark>
                      <strong>{term}</strong>
                    </span>
                  </DescriptionTerm>
                  <DescriptionDetails>{details}</DescriptionDetails>
                </DescriptionListItem>
              ))}
            </DescriptionList>
          </GridItem>
        </Grid>
      </CardContent>
    </Card>
  );
}
