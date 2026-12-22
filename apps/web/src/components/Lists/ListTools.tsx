import { Segmented } from "@web/components/Form/Segmented";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import type { SortOrder } from "@web/library/files";
import { changePreferences, usePreferences } from "@web/preferences";
import type { FC } from "react";

const ORDERS: Record<SortOrder, string> = { modified: "Modified", name: "Name" };

type ListToolsProps = {
  order: SortOrder;
  onOrder: (order: SortOrder) => void;
};

/** The order of a list, and whether it is a list or a grid. */
export const ListTools: FC<ListToolsProps> = ({ order, onOrder }) => {
  const { view } = usePreferences();
  return (
    <div className="flex items-center gap-3">
      <Menu
        label={`Sort by ${ORDERS[order]}`}
        trigger={
          <>
            <LineIcon name="sort" className="size-4" />
            {ORDERS[order]}
            <LineIcon name="chevronDown" className="size-3.5" />
          </>
        }
        triggerClassName="flex h-9 items-center gap-2 rounded-md px-2 text-[13px] font-medium hover:bg-hover sm:h-8"
      >
        {(["modified", "name"] as const).map((option) => (
          <MenuItem
            key={option}
            icon={option === order ? "check" : undefined}
            onSelect={() => onOrder(option)}
          >
            {ORDERS[option]}
          </MenuItem>
        ))}
      </Menu>
      <Segmented
        label="View"
        value={view}
        options={[
          { value: "list", label: "List", content: <LineIcon name="list" className="size-4" /> },
          { value: "grid", label: "Grid", content: <LineIcon name="grid" className="size-4" /> },
        ]}
        onChange={(next) => changePreferences({ view: next })}
      />
    </div>
  );
};
