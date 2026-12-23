import genericErrorIllustration from "@web/assets/images/generic-error.svg";
import Button from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import type { FC, ReactNode } from "react";

type ErrorViewProps = {
  title?: string;
  children?: ReactNode;
  /** Absent when another try cannot help. */
  onRetry?: () => void;
  /** Another way out, below the first. */
  action?: ReactNode;
};

export const ErrorView: FC<ErrorViewProps> = ({
  title = "Something Went Wrong",
  children = "An unexpected error occurred.",
  onRetry,
  action,
}) => (
  <CenteredPage>
    <img src={genericErrorIllustration} alt="" className="mx-auto mb-6 h-48 w-auto" />
    <h1 className="page-heading">{title}</h1>
    <div className="mt-2 text-muted">{children}</div>
    {onRetry && (
      <Button onClick={onRetry} className="mt-5">
        Try Again
      </Button>
    )}
    {action && <div className="mt-3">{action}</div>}
  </CenteredPage>
);
