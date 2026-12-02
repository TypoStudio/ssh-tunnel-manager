import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useStore } from "./store";
import type { UpdateInfo } from "./types";
import { TunnelsPane } from "./views/TunnelsPane";
import { SSHConfigPane } from "./views/SSHConfigPane";
import { SettingsDialog } from "./views/SettingsDialog";
import { ImportDialog } from "./views/ImportDialog";
import { HelpDialog } from "./views/HelpDialog";
import { ProcessListDialog } from "./views/ProcessListDialog";
import { UpdateDialog } from "./views/UpdateDialog";
import {
  IconGear,
  IconHelp,
  IconImport,
  IconList,
} from "./icons";

type Tab = "tunnels" | "sshconfig";

export default function App() {
  const { t, i18n } = useTranslation();
  const init = useStore((s) => s.init);
  const settings = useStore((s) => s.settings);
  const [tab, setTab] = useState<Tab>("tunnels");
  const [showSettings, setShowSettings] = useState(false);
  const [showImport, setShowImport] = useState(false);
  const [showHelp, setShowHelp] = useState(false);
  const [showProcesses, setShowProcesses] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);

  useEffect(() => {
    init();
    const unlisten: Array<Promise<() => void>> = [
      listen("open-settings", () => setShowSettings(true)),
      listen("open-check-updates", () => setShowSettings(true)),
      listen<UpdateInfo>("update-available", (event) => {
        setUpdateInfo(event.payload);
      }),
    ];
    return () => {
      unlisten.forEach((p) => p.then((fn) => fn()));
    };
  }, [init]);

  useEffect(() => {
    if (settings.language && settings.language !== "system") {
      i18n.changeLanguage(settings.language);
    }
  }, [settings.language, i18n]);

  return (
    <div className="flex h-full flex-col">
      <header
        className="titlebar"
        data-tauri-drag-region=""
        onMouseDown={(e) => {
          const t = e.target as HTMLElement;
          if (t.closest("button, input, select, a, .segmented")) return;
          if (e.buttons === 1) getCurrentWindow().startDragging().catch(() => {});
        }}
      >
        <div className="w-[76px] shrink-0" data-tauri-drag-region="" />
        <div className="segmented" data-tauri-drag-region="">
          <button
            className={tab === "tunnels" ? "is-active" : ""}
            onClick={() => setTab("tunnels")}
          >
            {t("Tunnels")}
          </button>
          <button
            className={tab === "sshconfig" ? "is-active" : ""}
            onClick={() => setTab("sshconfig")}
          >
            {t("SSH Config")}
          </button>
        </div>
        <div className="flex-1" data-tauri-drag-region="" />
        <div className="flex items-center gap-0.5">
          <button
            className="btn-icon"
            onClick={() => setShowProcesses(true)}
            title={t("Processes")}
          >
            <IconList />
          </button>
          <button
            className="btn-icon"
            onClick={() => setShowImport(true)}
            title={t("Import")}
          >
            <IconImport />
          </button>
          <button
            className="btn-icon"
            onClick={() => setShowSettings(true)}
            title={t("Settings")}
          >
            <IconGear />
          </button>
          <button
            className="btn-icon"
            onClick={() => setShowHelp(true)}
            title={t("Help")}
          >
            <IconHelp />
          </button>
        </div>
      </header>
      <main className="flex-1 overflow-hidden">
        {tab === "tunnels" ? <TunnelsPane /> : <SSHConfigPane />}
      </main>
      {showSettings && <SettingsDialog onClose={() => setShowSettings(false)} />}
      {showImport && <ImportDialog onClose={() => setShowImport(false)} />}
      {showHelp && <HelpDialog onClose={() => setShowHelp(false)} />}
      {showProcesses && <ProcessListDialog onClose={() => setShowProcesses(false)} />}
      {updateInfo && (
        <UpdateDialog info={updateInfo} onClose={() => setUpdateInfo(null)} />
      )}
    </div>
  );
}
