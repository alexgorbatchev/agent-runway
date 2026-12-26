import type { ReactElement } from "react";
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@alexgorbatchev/shadcn/chart";
import { Area, CartesianGrid, ComposedChart, Line, ReferenceDot, ReferenceLine, XAxis, YAxis } from "recharts";
import { chartRows } from "../lib/chartRows";
import { formatMoment, formatTick } from "../lib/dateUtils";
import { timeTicks } from "../lib/timeTicks";
import type { ILimitChart } from "../types";
import { ReadingsTable } from "./ReadingsTable";

interface ILimitChartProps {
  chart: ILimitChart;
  label: string;
  willRunOut: boolean;
}

const CONFIG: ChartConfig = {
  used: { label: "Used", color: "var(--chart-1)" },
  projected: { label: "Projected", color: "var(--chart-1)" },
  estimated: { label: "Estimated", color: "var(--muted-foreground)" },
};

export function LimitChart({ chart, label, willRunOut }: ILimitChartProps): ReactElement {
  const latest = chart.points.at(-1);
  return (
    <div data-testid="LimitChart">
      <ChartContainer config={CONFIG} height={210} role="group" aria-label={label}>
        <ComposedChart
          accessibilityLayer
          data={chartRows(chart)}
          margin={{ top: 10, right: 32, bottom: 0, left: 0 }}
          title={label}
        >
          <CartesianGrid vertical={false} />
          <XAxis
            dataKey="at"
            type="number"
            scale="time"
            domain={[chart.starts_at, chart.resets_at]}
            ticks={timeTicks(chart.starts_at, chart.resets_at)}
            tickFormatter={formatTick}
            tickMargin={8}
            height={40}
            minTickGap={12}
          />
          <YAxis
            type="number"
            domain={[0, 100]}
            ticks={[0, 50, 100]}
            tickFormatter={(percent: number) => `${percent}%`}
            tickLine={false}
            axisLine={false}
            width={48}
          />
          <ReferenceLine y={100} stroke="var(--muted-foreground)" strokeDasharray="6 4" />
          <Line
            dataKey="estimated"
            stroke="var(--color-estimated)"
            strokeWidth={2}
            strokeDasharray="2 5"
            strokeLinecap="round"
            dot={false}
            activeDot={false}
            isAnimationActive={false}
          />
          <Area
            dataKey="used"
            type="linear"
            stroke="var(--color-used)"
            strokeWidth={2}
            fill="var(--color-used)"
            fillOpacity={0.1}
            isAnimationActive={false}
          />
          <Line
            dataKey="projected"
            stroke="var(--color-projected)"
            strokeWidth={2}
            strokeDasharray="2 5"
            strokeLinecap="round"
            dot={false}
            isAnimationActive={false}
          />
          {latest && (
            <ReferenceDot
              x={latest[0]}
              y={latest[1]}
              r={5}
              fill="var(--color-used)"
              stroke="var(--card)"
              strokeWidth={2}
            />
          )}
          {willRunOut && chart.projection && (
            <ReferenceDot
              x={chart.projection[0]}
              y={chart.projection[1]}
              r={5}
              fill="var(--destructive)"
              stroke="var(--card)"
              strokeWidth={2}
            />
          )}
          <ChartTooltip
            isAnimationActive={false}
            content={({ active, payload, label: at }) => (
              // Two lines share the point where they meet. One value is enough there.
              <ChartTooltipContent
                active={active}
                payload={payload.slice(-1)}
                label={at}
                labelFormatter={(value) => formatMoment(Number(value) * 1_000)}
                valueFormatter={(percent) => `${percent.toFixed(1)}%`}
              />
            )}
          />
        </ComposedChart>
      </ChartContainer>
      <ReadingsTable points={chart.points} />
    </div>
  );
}
