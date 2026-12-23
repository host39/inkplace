import { LineIcon, type LineIconName } from "@web/components/Icon/LineIcon";
import type { FC, ReactNode } from "react";

type NoticeTone = "info" | "success" | "warning" | "error";

const TONES: Record<NoticeTone, { classes: string; icon: LineIconName }> = {
  info: { classes: "bg-accent-soft text-accent-ink", icon: "info" },
  success: { classes: "bg-success-soft text-success", icon: "check" },
  warning: { classes: "bg-warning-soft text-warning", icon: "alert" },
  error: { classes: "bg-danger-soft text-danger", icon: "alert" },
};

type NoticeProps = {
  tone: NoticeTone;
  children: ReactNode;
  icon?: LineIconName;
  /** Buttons at the end. */
  actions?: ReactNode;
  /** `bar` fills the width of a page without rounded corners. */
  shape?: "box" | "bar";
};

export const Notice: FC<NoticeProps> = ({ tone, children, icon, actions, shape = "box" }) => (
  <div
    role={tone === "info" || tone === "success" ? "status" : "alert"}
    className={`flex flex-wrap items-center gap-x-3 gap-y-2 px-3.5 py-2.5 text-[13px] ${
      TONES[tone].classes
    } ${shape === "box" ? "rounded-lg" : ""}`}
  >
    <LineIcon name={icon ?? TONES[tone].icon} />
    <div className="min-w-0 flex-1 basis-48 break-words">{children}</div>
    {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
  </div>
);
