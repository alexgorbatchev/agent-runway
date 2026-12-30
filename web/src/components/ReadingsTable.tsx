import type { ReactElement } from "react";
import {
  CollapsibleContent,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@alexgorbatchev/shadcn";
import { formatMoment } from "../lib/dateUtils";
import type { Reading } from "../types";

interface IReadingsTableProps {
  points: Reading[];
}

const MAX_ROWS = 24;

/** The chart's figures as text, newest first. */
export function ReadingsTable({ points }: IReadingsTableProps): ReactElement {
  const step = Math.max(1, Math.ceil(points.length / MAX_ROWS));
  const rows = points.toReversed().filter((_, index) => index % step === 0);
  return (
    <CollapsibleContent data-testid="ReadingsTable">
      <Table density="compact">
        <TableHeader>
          <TableRow>
            <TableHead>Time</TableHead>
            <TableHead textAlign="end">Used</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map(([at, used]) => (
            <TableRow key={at}>
              <TableCell>{formatMoment(at * 1_000)}</TableCell>
              <TableCell textAlign="end">{used.toFixed(1)}%</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </CollapsibleContent>
  );
}
