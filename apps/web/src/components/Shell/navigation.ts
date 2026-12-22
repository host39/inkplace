import type { UserRole } from "@rsauth/contracts";
import type { LineIconName } from "@web/components/Icon/LineIcon";
import { KIND_NAMES, KINDS } from "@web/library/files";
import path, { KIND_PATHS } from "@web/routes/path";

type NavigationItem = { to: string; label: string; icon: LineIconName };

const home: NavigationItem = { to: path.home, label: "Home", icon: "home" };

export const RAIL_ITEMS: NavigationItem[] = [
  home,
  ...KINDS.map((kind) => ({ to: KIND_PATHS[kind], label: KIND_NAMES[kind].many, icon: kind })),
];

export const PHONE_ITEMS: NavigationItem[] = [
  home,
  { to: path.sources, label: "Sources", icon: "folder" },
  { to: path.search, label: "Search", icon: "search" },
];

export function settingsItems(role: UserRole): NavigationItem[] {
  const items: NavigationItem[] = [
    { to: path.settings, label: "General", icon: "settings" },
    { to: path.account, label: "Account", icon: "person" },
    { to: path.encryption, label: "Encryption", icon: "lock" },
  ];
  return role === "administrator"
    ? [...items, { to: path.people, label: "People", icon: "people" }]
    : items;
}

/** Marks the page that is open. */
export function railItemClass({ isActive }: { isActive: boolean }): string {
  return `rail-item ${isActive ? "rail-item-active" : "hover:bg-hover"}`;
}
