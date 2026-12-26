import type { ReactElement } from "react";
import { Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue, Text } from "@alexgorbatchev/shadcn";
import type { IPace } from "../types";

interface IPaceMeterProps {
  pace: IPace;
  /** The used share as worded by the service. */
  used: string;
}

/** The used share as a bar, with a mark where even use since the last reset would be. */
export function PaceMeter({ pace, used }: IPaceMeterProps): ReactElement {
  return (
    <div data-testid="PaceMeter">
      <Meter value={pace.used_percent} getAriaValueText={() => `${used}, ${pace.label}`}>
        <MeterLabel>Used</MeterLabel>
        <MeterValue>{() => used}</MeterValue>
        <div className="relative w-full">
          <MeterTrack>
            <MeterIndicator />
          </MeterTrack>
          <span
            aria-hidden="true"
            data-testid="PaceMeter--even"
            className="absolute -inset-y-1 w-0.5 -translate-x-1/2 bg-foreground ring-2 ring-card"
            style={{ left: `${pace.even_percent}%` }}
          />
        </div>
        <Text size="sm" tone="muted">
          {pace.label}
        </Text>
      </Meter>
    </div>
  );
}
