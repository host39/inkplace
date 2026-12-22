import { LineIcon } from "@web/components/Icon/LineIcon";
import { Notice } from "@web/components/Notice/Notice";
import type { OpenLink } from "@web/components/Search/useOpenLink";
import type { FC } from "react";

type LinkResultProps = {
  url: string;
  link: OpenLink;
  onOpen: () => void;
};

export const LinkResult: FC<LinkResultProps> = ({ url, link, onOpen }) => (
  <div className="flex flex-col gap-2">
    <button type="button" disabled={link.isRunning} className="menu-item" onClick={onOpen}>
      <LineIcon name="link" />
      <span className="font-medium">{link.isRunning ? "Opening" : "Open Link"}</span>
      <span className="truncate text-muted">{url}</span>
    </button>
    {link.error && <Notice tone="error">{link.error}</Notice>}
  </div>
);
