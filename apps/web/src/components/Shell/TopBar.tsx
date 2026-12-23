import icon from "@web/assets/images/inkspace-icon.svg";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { SearchBox } from "@web/components/Search/SearchBox";
import { AccountMenu } from "@web/components/Shell/AccountMenu";
import { settingsItems } from "@web/components/Shell/navigation";
import { useLibrary } from "@web/library/context";
import { describePlace, fileName, parentPath, sourceName } from "@web/library/files";
import { useOpenFolder } from "@web/library/useFolder";
import path, { folderPath } from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC, RefObject } from "react";
import { Link, useLocation } from "react-router-dom";

type PhoneTitle = {
  title: string;
  /** What the page is in. */
  subtitle?: string;
  /** Where the arrow goes. Without it the logo stands there. */
  back?: string;
};

/** A phone has no rail, so the bar says which page this is and leads back. */
function usePhoneTitle(): PhoneTitle {
  const { pathname } = useLocation();
  const { findSource } = useLibrary();
  const { user } = useSession();
  const folder = useOpenFolder();
  if (folder) {
    const source = findSource(folder.sourceId);
    const parent = { sourceId: folder.sourceId, path: parentPath(folder.path) };
    return folder.path
      ? {
          title: fileName(folder.path),
          subtitle: describePlace(source, parent.path),
          back: folderPath(parent),
        }
      : { title: sourceName(source), back: path.sources };
  }
  if (pathname === path.settings) {
    return { title: "Settings", back: path.home };
  }
  const setting = settingsItems(user.role).find(({ to }) => to === pathname);
  if (setting) {
    return { title: setting.label, back: path.settings };
  }
  return { title: pathname === path.sources ? "Sources" : "Inkspace" };
}

const PhoneTitle: FC = () => {
  const { title, subtitle, back } = usePhoneTitle();
  if (!back) {
    return (
      <Link to={path.home} className="flex items-center gap-2 text-lg font-semibold md:hidden">
        <img src={icon} alt="" className="size-[30px]" />
        {title}
      </Link>
    );
  }
  return (
    <div className="flex min-w-0 items-center gap-2 md:hidden">
      <Link
        to={back}
        aria-label="Back"
        className="-ml-2 flex size-10 shrink-0 items-center justify-center rounded-md hover:bg-hover"
      >
        <LineIcon name="back" className="size-5" />
      </Link>
      <div className="min-w-0">
        <div className="truncate text-lg leading-6 font-semibold">{title}</div>
        {subtitle && <div className="truncate text-xs text-muted">{subtitle}</div>}
      </div>
    </div>
  );
};

export const TopBar: FC<{ searchRef: RefObject<HTMLInputElement | null> }> = ({ searchRef }) => {
  const { pathname } = useLocation();
  return (
    <header
      className={`flex h-[60px] shrink-0 items-center gap-4 bg-surface px-4 md:h-[52px] md:border-b md:border-line ${
        // There, the box to search in is the top of the page.
        pathname === path.search ? "max-md:hidden" : ""
      }`}
    >
      <PhoneTitle />
      <Link
        to={path.home}
        className="flex min-w-[200px] items-center gap-2.5 text-[17px] font-semibold max-md:hidden"
      >
        <img src={icon} alt="" className="size-7" />
        Inkspace
      </Link>
      <div className="mx-auto w-full max-w-[640px] max-md:hidden">
        <SearchBox inputRef={searchRef} />
      </div>
      <div className="ml-auto flex shrink-0 justify-end md:min-w-[200px]">
        <AccountMenu />
      </div>
    </header>
  );
};
