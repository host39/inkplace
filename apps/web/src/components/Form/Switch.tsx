import type { FC } from "react";

type SwitchProps = {
  label: string;
  isOn: boolean;
  onChange: (isOn: boolean) => void;
};

export const Switch: FC<SwitchProps> = ({ label, isOn, onChange }) => (
  <button
    type="button"
    role="switch"
    aria-label={label}
    aria-checked={isOn}
    className={`flex h-[22px] w-[38px] rounded-full p-0.5 transition-colors ${
      isOn ? "bg-accent" : "bg-muted"
    }`}
    onClick={() => onChange(!isOn)}
  >
    <span
      className={`size-[18px] rounded-full bg-white transition-transform ${
        isOn ? "translate-x-4" : ""
      }`}
    />
  </button>
);
