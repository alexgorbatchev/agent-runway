import type { ReactElement } from "react";
import { IconText } from "@alexgorbatchev/shadcn";
import { ClaudeLogo } from "@alexgorbatchev/shadcn/assistant-ui/claude-logo";
import { OpenAILogo } from "@alexgorbatchev/shadcn/assistant-ui/open-ai-logo";
import antigravityLogo from "../assets/antigravity.svg";
import type { IProviderProps } from "../types";

export function ProviderName({ provider }: IProviderProps): ReactElement {
  let logo: ReactElement | undefined;
  switch (provider.id) {
    case "codex":
      logo = (
        <span className="text-muted-foreground">
          <OpenAILogo />
        </span>
      );
      break;
    case "claude":
      logo = <ClaudeLogo />;
      break;
    case "agy":
      logo = <img alt="" src={antigravityLogo} width={16} height={16} data-testid="ProviderName--antigravity-logo" />;
      break;
  }

  return (
    <span data-testid="ProviderName">
      <IconText line="text" startEnhancer={logo}>
        {provider.name}
      </IconText>
    </span>
  );
}
