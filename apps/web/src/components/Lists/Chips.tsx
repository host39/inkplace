import type { ReactNode } from "react";

type ChipOption<T extends string> = { value: T; label: ReactNode };

type ChipsProps<T extends string> = {
  label: string;
  value: T | undefined;
  options: ChipOption<T>[];
  /** Starts with a chip that clears the choice. Choosing the active one again does too. */
  hasAll?: boolean;
  onChange: (value: T | undefined) => void;
};

export function Chips<T extends string>({
  label,
  value,
  options,
  hasAll = false,
  onChange,
}: ChipsProps<T>) {
  return (
    <fieldset aria-label={label} className="flex shrink-0 gap-2">
      {hasAll && (
        <button
          type="button"
          aria-pressed={value === undefined}
          className={`chip ${value === undefined ? "chip-active" : ""}`}
          onClick={() => onChange(undefined)}
        >
          All
        </button>
      )}
      {options.map((option) => {
        const isActive = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            aria-pressed={isActive}
            className={`chip ${isActive ? "chip-active" : ""}`}
            onClick={() => onChange(isActive ? undefined : option.value)}
          >
            {option.label}
          </button>
        );
      })}
    </fieldset>
  );
}
