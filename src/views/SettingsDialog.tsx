import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useStore } from "../store";
import type { UpdateInfo } from "../types";
import { Modal } from "./Modal";
import appIcon from "../assets/app-icon.png";
import bmcButton from "../assets/bmc-button.png";
import githubMark from "../assets/github-mark.png";

type Tab = "general" | "about";

export function SettingsDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [tab, setTab] = useState<Tab>("general");

  return (
    <Modal title={t("Settings")} onClose={onClose} width="w-[520px]">
      <div className="flex gap-3">
        <nav className="flex w-32 shrink-0 flex-col gap-0.5">
          <SideButton active={tab === "general"} onClick={() => setTab("general")}>
            {t("General")}
          </SideButton>
          <SideButton active={tab === "about"} onClick={() => setTab("about")}>
            {t("About")}
          </SideButton>
        </nav>
        <div className="min-h-[280px] flex-1">
          {tab === "general" ? <GeneralTab /> : <AboutTab />}
        </div>
      </div>
    </Modal>
  );
}

function SideButton({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[12.5px] transition ${
        active
          ? "bg-accent/15 text-accent"
          : "text-neutral-600 hover:bg-black/5 dark:text-neutral-400 dark:hover:bg-white/5"
      }`}
    >
      {children}
    </button>
  );
}

function GeneralTab() {
  const { t, i18n } = useTranslation();
  const settings = useStore((s) => s.settings);
  const updateSettings = useStore((s) => s.updateSettings);
  const [checking, setChecking] = useState(false);
  const [status, setStatus] = useState<string>("");

  const checkUpdate = async () => {
    setChecking(true);
    setStatus("");
    try {
      const info = await invoke<UpdateInfo | null>("check_update");
      if (info) {
        // Hand off to the global UpdateDialog via the same event auto-check uses.
        const { emit } = await import("@tauri-apps/api/event");
        await emit("update-available", info);
      } else {
        setStatus(t("Up to date"));
      }
    } catch (e) {
      setStatus(String(e));
    } finally {
      setChecking(false);
    }
  };

  return (
    <div className="space-y-4">
      <Check
        label={t("Launch at Login")}
        checked={settings.launchAtLogin}
        onChange={(v) => updateSettings({ ...settings, launchAtLogin: v })}
      />
      <Check
        label={t("Open Manager on Launch")}
        checked={settings.openManagerOnLaunch}
        onChange={(v) => updateSettings({ ...settings, openManagerOnLaunch: v })}
      />
      <Check
        label={t("Check for Updates Automatically")}
        checked={settings.autoCheckForUpdates}
        onChange={(v) => updateSettings({ ...settings, autoCheckForUpdates: v })}
      />
      <label className="block space-y-2 pt-2">
        <div className="label">{t("Language")}</div>
        <select
          className="select"
          value={settings.language}
          onChange={(e) => {
            const lang = e.target.value;
            updateSettings({ ...settings, language: lang });
            i18n.changeLanguage(lang === "system" ? undefined : lang);
          }}
        >
          <option value="system">{t("System")}</option>
          <option value="en">{t("English")}</option>
          <option value="ko">{t("Korean")}</option>
        </select>
      </label>
      <div className="flex items-center gap-2 pt-2">
        <button className="btn" onClick={checkUpdate} disabled={checking}>
          {t("Check for Updates")}
        </button>
        {status && <span className="text-xs text-neutral-500">{status}</span>}
      </div>
    </div>
  );
}

function AboutTab() {
  const { t } = useTranslation();
  const [version, setVersion] = useState("");

  useEffect(() => {
    getVersion().then(setVersion).catch(() => {});
  }, []);

  const github = "https://github.com/TypoStudio/ssh-tunnel-for-macos";
  const bmc = "https://www.buymeacoffee.com/typ0s2d10";

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <img src={appIcon} alt="" className="h-14 w-14" draggable={false} />
        <div>
          <div className="text-[14px] font-semibold">{t("SSH Tunnel Manager")}</div>
          <div className="text-[11.5px] text-neutral-500">
            {t("Version")} {version}
          </div>
        </div>
      </div>

      <div className="text-[11.5px] text-neutral-500">
        Copyright © 2026 TypoStudio (typ0s2d10@gmail.com)
      </div>

      <div className="divider" />

      <div className="flex items-center gap-2">
        <button
          className="transition hover:opacity-80"
          onClick={() => openUrl(github)}
          title="GitHub"
        >
          <img src={githubMark} alt="GitHub" className="h-[40px] w-auto dark:invert" draggable={false} />
        </button>
        <button
          className="transition hover:opacity-80"
          onClick={() => openUrl(bmc)}
          title="Buy Me a Coffee"
        >
          <img src={bmcButton} alt="Buy Me a Coffee" className="h-[40px] w-auto" draggable={false} />
        </button>
      </div>
    </div>
  );
}

function Check({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label className="flex cursor-pointer items-center gap-2">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="h-4 w-4 accent-accent"
      />
      <span className="text-sm">{label}</span>
    </label>
  );
}
