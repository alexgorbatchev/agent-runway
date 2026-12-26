import type { ReactElement } from "react";
import { RotateCwIcon } from "lucide-react";
import { Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue, Text } from "@alexgorbatchev/shadcn";
import type { IPace } from "../types";

interface IPaceMeterProps {
  pace: IPace;
  /** The used share as worded by the service. */
  used: string;
}

/** The used share as a bar, with a mark where even use since the last reset would be, and what the next reset gives back. */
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
        {pace.refill && (
          <div className="flex items-center gap-1.5 text-muted-foreground">
            <RotateCwIcon role="img" aria-label="At reset" size={14} />
            <Text size="sm" tone="muted">
              {pace.refill}
            </Text>
          </div>
        )}
        <div className="ms-auto">
          <Text size="sm" tone="muted">
            {pace.label}
          </Text>
        </div>
      </Meter>
    </div>
  );
}
