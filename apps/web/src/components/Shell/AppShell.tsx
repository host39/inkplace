import icon from "@web/assets/images/inkspace-icon.svg";
import { DialogHost } from "@web/components/Dialogs/DialogHost";
import { DetailsPanel } from "@web/components/Files/DetailsPanel";
import { SearchBox } from "@web/components/Search/SearchBox";
import { AccountMenu } from "@web/components/Shell/AccountMenu";
import { BottomNavigation } from "@web/components/Shell/BottomNavigation";
import { SettingsRail } from "@web/components/Shell/SettingsRail";
import { SideRail } from "@web/components/Shell/SideRail";
import { useShortcuts } from "@web/components/Shell/useShortcuts";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useLibrary } from "@web/library/context";
import path from "@web/routes/path";
import { type FC, Suspense, useCallback, useEffect, useRef } from "react";
import { Link, Outlet, useLocation } from "react-router-dom";

/** The frame around every page except the editor. */
export const AppShell: FC = () => {
  const search = useRef<HTMLInputElement>(null);
  const { showDetails } = useLibrary();
  const { pathname } = useLocation();
  useShortcuts(useCallback(() => search.current?.focus(), []));

  // biome-ignore lint/correctness/useExhaustiveDependencies: details belong to the list on screen.
  useEffect(() => showDetails(undefined), [pathname, showDetails]);

  return (
    <div className="flex h-dvh flex-col">
      <header className="flex h-14 shrink-0 items-center gap-4 border-b border-line bg-surface px-4 md:h-[52px]">
        <Link
          to={path.home}
          className="flex items-center gap-2.5 text-[17px] font-semibold md:min-w-[200px]"
        >
          <img src={icon} alt="" className="size-7" />
          Inkspace
        </Link>
        <div className="mx-auto w-full max-w-[640px] max-md:hidden">
          <SearchBox inputRef={search} />
        </div>
        <div className="ml-auto flex shrink-0 justify-end md:min-w-[200px]">
          <AccountMenu />
        </div>
      </header>
      <div className="flex min-h-0 flex-1 max-md:flex-col">
        {pathname.startsWith(path.settings) ? <SettingsRail /> : <SideRail />}
        <div className="flex min-h-0 min-w-0 flex-1 bg-surface md:rounded-tl-xl md:border-l md:border-line">
          <main className="flex min-w-0 flex-1 flex-col overflow-y-auto px-4 pt-3 pb-24 md:px-7 md:py-[22px]">
            <Suspense fallback={<DefaultLoading />}>
              <Outlet />
            </Suspense>
          </main>
          <DetailsPanel />
        </div>
      </div>
      <BottomNavigation />
      <DialogHost />
    </div>
  );
};
