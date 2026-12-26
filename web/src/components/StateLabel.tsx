import type { ReactElement } from "react";
import { CircleCheckIcon, CircleDashedIcon, CircleXIcon, TriangleAlertIcon, type LucideIcon } from "lucide-react";
import { IconText } from "@alexgorbatchev/shadcn";
import type { State } from "../types";

interface IStateLabelProps {
  state: State;
  children: string;
}

const ICONS: Record<State, LucideIcon> = {
  exhausted: CircleXIcon,
  runs_out: TriangleAlertIcon,
  lasts: CircleCheckIcon,
  unknown: CircleDashedIcon,
};
const TONES: Record<State, string> = {
  exhausted: "text-destructive",
  runs_out: "text-warning",
  lasts: "text-success",
  unknown: "text-muted-foreground",
};

/** A prediction with the icon of its state. The words carry the meaning on their own. */
export function StateLabel({ state, children }: IStateLabelProps): ReactElement {
  const Icon = ICONS[state];
  return (
    <span data-testid="StateLabel" data-state={state}>
      <IconText
        startEnhancer={
          <span className={TONES[state]}>
            <Icon aria-hidden="true" size="1em" />
          </span>
        }
      >
        {children}
      </IconText>
    </span>
  );
}
