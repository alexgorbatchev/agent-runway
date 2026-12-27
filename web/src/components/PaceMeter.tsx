import type { ReactElement } from "react";
import { PaceMeter as SharedPaceMeter } from "@alexgorbatchev/shadcn";
import type { IPace } from "../types";

interface IPaceMeterProps {
  pace: IPace;
  used: string;
}

export function PaceMeter({ pace, used }: IPaceMeterProps): ReactElement {
  return (
    <SharedPaceMeter
      label="Used"
      value={pace.used_percent}
      target={pace.even_percent}
      valueLabel={used}
      paceLabel={pace.label}
      refill={pace.refill ? { label: "At reset", value: pace.refill } : undefined}
    />
  );
}
