import { DialogHost } from "@web/components/Dialogs/DialogHost";
import { DetailsPanel } from "@web/components/Files/DetailsPanel";
import { BottomNavigation } from "@web/components/Shell/BottomNavigation";
import { SettingsRail } from "@web/components/Shell/SettingsRail";
import { SideRail } from "@web/components/Shell/SideRail";
import { TopBar } from "@web/components/Shell/TopBar";
import { useShortcuts } from "@web/components/Shell/useShortcuts";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useLibrary } from "@web/library/context";
import path from "@web/routes/path";
import { type FC, Suspense, useCallback, useEffect, useRef } from "react";
import { Outlet, useLocation } from "react-router-dom";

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
      <TopBar searchRef={search} />
      <div className="flex min-h-0 flex-1 max-md:flex-col">
        {pathname.startsWith(path.settings) ? <SettingsRail /> : <SideRail />}
        <div className="flex min-h-0 min-w-0 flex-1 bg-surface md:rounded-tl-xl md:border-l md:border-line">
          <main className="flex min-w-0 flex-1 flex-col overflow-y-auto px-4 pb-24 md:px-7 md:py-[22px]">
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
