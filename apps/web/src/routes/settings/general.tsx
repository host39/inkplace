import { Segmented } from "@web/components/Form/Segmented";
import { SettingRow } from "@web/components/Form/SettingRow";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ACCENTS, changePreferences, type Preferences, usePreferences } from "@web/preferences";
import type { FC } from "react";

const SWATCHES: Record<Preferences["accent"], string> = {
  cobalt: "#2443a6",
  indigo: "#4338ca",
  teal: "#0f766e",
  green: "#137333",
  orange: "#c2410c",
  rose: "#be123c",
  graphite: "#3f4350",
};

function choice<T extends string>(value: T, label: string) {
  return { value, label, content: label };
}

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** Kept on this device, not in the account. */
const GeneralPage: FC = () => {
  const { theme, accent, view, openIn } = usePreferences();
  return (
    <div className="max-w-3xl">
      <PageTitle page="Settings" />
      <h1 className="page-heading mb-3">General</h1>
      <SettingRow label="Theme">
        <Segmented
          label="Theme"
          value={theme}
          options={[choice("light", "Light"), choice("dark", "Dark"), choice("system", "System")]}
          onChange={(next) => changePreferences({ theme: next })}
        />
      </SettingRow>
      <SettingRow label="Accent Color">
        <fieldset aria-label="Accent Color" className="flex gap-2.5">
          {ACCENTS.map((option) => (
            <button
              key={option}
              type="button"
              aria-label={capitalize(option)}
              aria-pressed={option === accent}
              title={capitalize(option)}
              style={{ backgroundColor: SWATCHES[option] }}
              className={`size-7 rounded-full outline-offset-2 ${
                option === accent ? "outline-2 outline-ink" : ""
              }`}
              onClick={() => changePreferences({ accent: option })}
            />
          ))}
        </fieldset>
      </SettingRow>
      <SettingRow label="Default View">
        <Segmented
          label="Default View"
          value={view}
          options={[choice("list", "List"), choice("grid", "Grid")]}
          onChange={(next) => changePreferences({ view: next })}
        />
      </SettingRow>
      <SettingRow label="Open Files In">
        <Segmented
          label="Open Files In"
          value={openIn}
          options={[choice("new-tab", "New Tab"), choice("same-tab", "Same Tab")]}
          onChange={(next) => changePreferences({ openIn: next })}
        />
      </SettingRow>
    </div>
  );
};

export default GeneralPage;
