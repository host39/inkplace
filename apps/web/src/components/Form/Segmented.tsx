import type { ReactNode } from "react";

type SegmentedProps<T extends string> = {
  label: string;
  value: T;
  options: { value: T; content: ReactNode; label: string }[];
  onChange: (value: T) => void;
};

/** A few choices side by side, one of them on. */
export function Segmented<T extends string>({
  label,
  value,
  options,
  onChange,
}: SegmentedProps<T>) {
  return (
    <fieldset aria-label={label} className="flex overflow-hidden rounded-md border border-line">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-label={option.label}
          aria-pressed={option.value === value}
          title={option.label}
          className={`flex h-10 items-center border-line px-2.5 text-[13px] font-medium not-first:border-l sm:h-8 ${
            option.value === value ? "bg-accent-soft text-accent-ink" : "text-muted hover:bg-hover"
          }`}
          onClick={() => onChange(option.value)}
        >
          {option.content}
        </button>
      ))}
    </fieldset>
  );
}
