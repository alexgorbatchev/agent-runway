import type { ReactElement } from "react";
import { CircleCheckIcon, CircleDashedIcon, CircleXIcon, TriangleAlertIcon, type LucideIcon } from "lucide-react";
import {
  Alert,
  AlertDescription,
  AlertTitle,
  Text,
  type TextSize,
  type TextTone,
  type TextWeight,
} from "@alexgorbatchev/shadcn";
import type { State } from "../types";

interface IStateLabelProps {
  state: State;
  children: string;
  size?: TextSize;
  weight?: TextWeight;
  alert?: boolean;
  description?: string | null;
}

const ICONS: Record<State, LucideIcon> = {
  exhausted: CircleXIcon,
  runs_out: TriangleAlertIcon,
  lasts: CircleCheckIcon,
  unknown: CircleDashedIcon,
};

const TONES: Record<State, TextTone> = {
  exhausted: "destructive",
  runs_out: "warning",
  lasts: "success",
  unknown: "muted",
};

/** A prediction with the icon of its state. The words carry the meaning on their own. */
export function StateLabel({
  state,
  children,
  size,
  weight,
  alert = false,
  description,
}: IStateLabelProps): ReactElement {
  const Icon = ICONS[state];
  if (alert && (state === "runs_out" || state === "exhausted")) {
    return (
      <Alert
        variant={state === "runs_out" ? "warning" : "destructive"}
        role="note"
        data-testid="StateLabel"
        data-state={state}
      >
        <Icon aria-hidden="true" />
        <AlertTitle>{children}</AlertTitle>
        {description && <AlertDescription>{description}</AlertDescription>}
      </Alert>
    );
  }
  return (
    <Text
      render={<span />}
      size={size}
      weight={weight}
      tone={TONES[state]}
      tabular
      iconLine="text"
      startEnhancer={<Icon aria-hidden="true" size="1em" />}
      data-testid="StateLabel"
      data-state={state}
    >
      {children}
    </Text>
  );
}
