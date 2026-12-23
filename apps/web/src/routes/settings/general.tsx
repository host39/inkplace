import { Segmented } from "@web/components/Form/Segmented";
import { SettingRow } from "@web/components/Form/SettingRow";
import { Switch } from "@web/components/Form/Switch";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { settingsItems } from "@web/components/Shell/navigation";
import { isApp } from "@web/device/app";
import {
  ACCENTS,
  changePreferences,
  type Preferences,
  REGIONS,
  usePreferences,
} from "@web/preferences";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

const SWATCHES: Record<Preferences["accent"], string> = {
  indigo: "#4338ca",
  blue: "#1a56db",
  teal: "#0f766e",
  green: "#137333",
  orange: "#c2410c",
  rose: "#be123c",
  graphite: "#3f4350",
};

const REGION_NAMES: Record<Preferences["region"], string> = {
  device: "Same as This Device",
  "en-AU": "English (Australia)",
  "en-CA": "English (Canada)",
  "en-GB": "English (United Kingdom)",
  "en-IN": "English (India)",
  "en-US": "English (United States)",
};

function choice<T extends string>(value: T, label: string) {
  return { value, label, content: label };
}

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

type SectionProps = {
  title: string;
  children: ReactNode;
  /** Large screens show the same in the rail and the menu of the account. */
  isPhoneOnly?: boolean;
};

const Section: FC<SectionProps> = ({ title, children, isPhoneOnly = false }) => (
  <section className={isPhoneOnly ? "md:hidden" : ""}>
    <h2 className="border-b border-line pt-6 pb-2 text-[13px] font-semibold text-muted md:hidden">
      {title}
    </h2>
    {children}
  </section>
);

const Fact: FC<{ label: string; children: ReactNode }> = ({ label, children }) => (
  <div className="flex min-h-[57px] items-center justify-between gap-4 border-b border-line">
    <span className="font-medium">{label}</span>
    <span className="truncate text-muted">{children}</span>
  </div>
);

const PageLink: FC<{ to: string; label: string }> = ({ to, label }) => (
  <Link
    to={to}
    className="flex min-h-[57px] items-center justify-between border-b border-line font-medium"
  >
    {label}
    <LineIcon name="chevronRight" className="size-4 text-muted" />
  </Link>
);

/** Kept on this device, not in the account. */
const GeneralPage: FC = () => {
  const { theme, accent, view, openIn, showsUnreachable, region } = usePreferences();
  const { user, signOut } = useSession();
  const items = settingsItems(user.role);
  const linksTo = (...pages: string[]) =>
    items
      .filter(({ to }) => pages.includes(to))
      .map(({ to, label }) => <PageLink key={to} to={to} label={label} />);

  return (
    <div className="max-md:pb-4">
      <PageTitle page="Settings" />
      <h1 className="page-heading mb-2 max-md:hidden">General</h1>
      <Section title="Appearance">
        <SettingRow label="Theme" hint="Light, dark, or follow this device.">
          <Segmented
            label="Theme"
            value={theme}
            options={[choice("light", "Light"), choice("dark", "Dark"), choice("system", "System")]}
            onChange={(next) => changePreferences({ theme: next })}
          />
        </SettingRow>
        <SettingRow label="Accent Color" hint="Used for buttons, selection and links.">
          <fieldset aria-label="Accent Color" className="flex flex-wrap gap-3 max-md:gap-4">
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
      </Section>
      <Section title="Files">
        <SettingRow label="Default View" hint="How file lists open.">
          <Segmented
            label="Default View"
            value={view}
            options={[choice("list", "List"), choice("grid", "Grid")]}
            onChange={(next) => changePreferences({ view: next })}
          />
        </SettingRow>
        {!isApp && (
          <SettingRow label="Open Files In" hint="Where the editor opens.">
            <Segmented
              label="Open Files In"
              value={openIn}
              options={[choice("new-tab", "New Tab"), choice("same-tab", "Same Tab")]}
              onChange={(next) => changePreferences({ openIn: next })}
            />
          </SettingRow>
        )}
        <SettingRow
          label="Show Unreachable Sources on Home"
          hint="Keep their files listed, grayed out, until they reconnect."
        >
          <Switch
            label="Show Unreachable Sources on Home"
            isOn={showsUnreachable}
            onChange={(next) => changePreferences({ showsUnreachable: next })}
          />
        </SettingRow>
        <SettingRow label="Region" hint="How dates, times and numbers look.">
          <select
            aria-label="Region"
            className="field-input max-w-60 sm:w-60"
            value={region}
            onChange={(event) => {
              const next = REGIONS.find((option) => option === event.target.value);
              changePreferences({ region: next });
            }}
          >
            {REGIONS.map((option) => (
              <option key={option} value={option}>
                {REGION_NAMES[option]}
              </option>
            ))}
          </select>
        </SettingRow>
      </Section>
      <Section title="Connection" isPhoneOnly>
        <Fact label="Server">{window.location.host}</Fact>
        {linksTo(path.documentEditor, path.certificates)}
      </Section>
      <Section title="Account" isPhoneOnly>
        <Fact label="Signed In as">{user.username}</Fact>
        {linksTo(path.account, path.encryption, path.people)}
        <button
          type="button"
          className="flex min-h-[57px] w-full items-center font-medium text-danger"
          onClick={signOut}
        >
          Sign Out
        </button>
      </Section>
    </div>
  );
};

export default GeneralPage;
