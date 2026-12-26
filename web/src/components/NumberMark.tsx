import type { ReactElement } from "react";

interface INumberMarkProps {
  children: number;
}

/** A circled number that ties a part of a picture to its explanation. */
export function NumberMark({ children }: INumberMarkProps): ReactElement {
  return (
    <span
      data-testid="NumberMark"
      className="flex size-5 shrink-0 items-center justify-center rounded-full border border-muted-foreground bg-card text-xs leading-none text-foreground"
    >
      {children}
    </span>
  );
}
