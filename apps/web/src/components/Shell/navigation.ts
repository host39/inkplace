import type { UserRole } from "@rsauth/contracts";
import type { LineIconName } from "@web/components/Icon/LineIcon";
import { KIND_NAMES, KINDS } from "@web/library/files";
import path, { KIND_PATHS } from "@web/routes/path";

type NavigationItem = { to: string; label: string; icon: LineIconName };

export const HOME: NavigationItem = { to: path.home, label: "Home", icon: "home" };

export const KIND_ITEMS = KINDS.map((kind) => ({
  kind,
  to: KIND_PATHS[kind],
  label: KIND_NAMES[kind].many,
  icon: kind,
}));

export const PHONE_ITEMS: NavigationItem[] = [
  HOME,
  { to: path.sources, label: "Sources", icon: "folder" },
  { to: path.search, label: "Search", icon: "search" },
];

export function settingsItems(role: UserRole): NavigationItem[] {
  const isAdministrator = role === "administrator";
  const items: (NavigationItem & { isShown?: boolean })[] = [
    { to: path.settings, label: "General", icon: "settings" },
    { to: path.documentEditor, label: "Document Editor", icon: "document" },
    {
      to: path.certificates,
      label: "Trusted Certificates",
      icon: "certificate",
      isShown: isAdministrator,
    },
    { to: path.account, label: "Account", icon: "person" },
    { to: path.encryption, label: "Encryption", icon: "lock" },
    { to: path.people, label: "People", icon: "people", isShown: isAdministrator },
  ];
  return items.filter(({ isShown = true }) => isShown);
}

/** Marks the page that is open. */
export function railItemClass({ isActive }: { isActive: boolean }): string {
  return `rail-item ${isActive ? "rail-item-active" : "hover:bg-hover"}`;
}
