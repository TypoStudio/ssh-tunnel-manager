import { useTranslation } from "react-i18next";
import { getVersion } from "@tauri-apps/api/app";
import { useEffect, useState, type ReactNode } from "react";
import { Modal } from "./Modal";
import {
  IconCheck,
  IconCopy,
  IconFolder,
  IconImport,
  IconList,
  IconPlay,
  IconPlus,
  IconServer,
  IconTerminal,
  IconTrash,
} from "../icons";

type Entry = [icon: ReactNode, key: string];

export function HelpDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const [version, setVersion] = useState("");

  useEffect(() => {
    getVersion().then(setVersion).catch(() => {});
  }, []);

  return (
    <Modal
      title={t("Help")}
      onClose={onClose}
      width="w-[560px]"
      footer={
        <button className="btn" onClick={onClose}>
          {t("Close")}
        </button>
      }
    >
      <div className="space-y-5">
        <div>
          <div className="text-base font-semibold">{t("SSH Tunnel Manager")}</div>
          <div className="text-xs text-neutral-500">
            {t("Version")} {version}
          </div>
        </div>

        <Section
          title={t("Tunnel Management")}
          items={[
            [<IconPlus />, "Add a new tunnel with the + button in the toolbar."],
            [<IconPlay />, "Click Connect/Disconnect to toggle the connection."],
            [<IconCheck />, "Edit tunnel settings in the detail pane."],
            [<IconTrash />, "Right-click a tunnel to delete it."],
          ]}
        />

        <Section
          title={t("Tunnel Types")}
          items={[
            [<Arrow dir="right" />, "Local (-L): Forward a local port to a remote destination."],
            [<Arrow dir="left" />, "Remote (-R): Forward a remote port to a local destination."],
            [<IconServer />, "Dynamic (-D): SOCKS proxy through the SSH server."],
          ]}
        />

        <Section
          title={t("Authentication")}
          items={[
            [<IconFolder />, "Identity File: Select an SSH private key file."],
            [<IconCheck />, "Password: Stored securely in the system keychain."],
          ]}
        />

        <Section
          title={t("SSH Config")}
          items={[
            [<IconList />, "Browse and edit hosts in the SSH Config tab."],
            [<IconFolder />, "Open config files in an external editor."],
            [<IconList />, "Load SSH Config hosts into a tunnel."],
          ]}
        />

        <Section
          title={t("Share & Import")}
          items={[
            [<IconCopy />, "Copy Share String to share configs as sshtunnel:// URLs."],
            [<IconImport />, "Import configs from a share string or URL."],
            [<IconTerminal />, "Copy CLI Command to get the equivalent ssh command."],
          ]}
        />

        <Section
          title={t("Menu Bar")}
          items={[
            [<IconList />, "Quick connect/disconnect tunnels from the menu bar."],
            [<IconCheck />, "Auto-connect on launch and disconnect on quit per tunnel."],
            [<IconTerminal />, "Monitor running SSH processes from the toolbar."],
          ]}
        />

        <div>
          <h3 className="mb-2 text-[13px] font-semibold">{t("Keyboard Shortcuts")}</h3>
          <div className="grid grid-cols-[56px_1fr] gap-y-1 text-[12px]">
            <Shortcut keys="⌘N" label="Create new tunnel" />
            <Shortcut keys="⌘M" label="Open Manager from menu bar" />
            <Shortcut keys="⌘," label="Open Settings" />
            <Shortcut keys="⌘Q" label="Quit application" />
            <Shortcut keys="Esc" label="Close dialog" />
          </div>
        </div>

      </div>
    </Modal>
  );
}

function Section({ title, items }: { title: string; items: Entry[] }) {
  const { t } = useTranslation();
  return (
    <div>
      <h3 className="mb-2 text-[13px] font-semibold">{t(title)}</h3>
      <ul className="space-y-1.5">
        {items.map(([icon, key], i) => (
          <li key={i} className="flex items-start gap-2 text-[12px] text-neutral-600 dark:text-neutral-400">
            <span className="mt-0.5 shrink-0 text-neutral-400">{icon}</span>
            <span>{t(key)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Shortcut({ keys, label }: { keys: string; label: string }) {
  const { t } = useTranslation();
  return (
    <>
      <span className="font-mono text-[11px] text-neutral-500">{keys}</span>
      <span className="text-neutral-600 dark:text-neutral-400">{t(label)}</span>
    </>
  );
}

function Arrow({ dir }: { dir: "right" | "left" }) {
  return (
    <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2}
      strokeLinecap="round" strokeLinejoin="round">
      {dir === "right" ? (
        <>
          <line x1="5" y1="12" x2="19" y2="12" />
          <polyline points="12 5 19 12 12 19" />
        </>
      ) : (
        <>
          <line x1="19" y1="12" x2="5" y2="12" />
          <polyline points="12 5 5 12 12 19" />
        </>
      )}
    </svg>
  );
}
