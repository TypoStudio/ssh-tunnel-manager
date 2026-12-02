import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { UpdateInfo } from "../types";
import { Modal } from "./Modal";

interface Progress {
  downloaded: number;
  total: number;
}

export function UpdateDialog({
  info,
  onClose,
}: {
  info: UpdateInfo;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState<string>("");

  useEffect(() => {
    let unlisten: UnlistenFn | undefined;
    listen<Progress>("update-download-progress", (e) => {
      setProgress(e.payload);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, []);

  const install = async () => {
    if (!info.downloadUrl) {
      await openUrl(info.htmlUrl);
      return;
    }
    setInstalling(true);
    setError("");
    try {
      await invoke("install_update", { downloadUrl: info.downloadUrl });
      // App exits during install; if we return here the exit was deferred.
    } catch (e) {
      setError(String(e));
      setInstalling(false);
    }
  };

  const percent = progress && progress.total > 0
    ? Math.round((progress.downloaded / progress.total) * 100)
    : null;

  return (
    <Modal
      title={t("Update Available")}
      onClose={installing ? () => {} : onClose}
      width="w-[420px]"
      footer={
        installing ? (
          <span className="text-[12px] text-neutral-500">
            {percent !== null ? `${percent}%` : t("Preparing...")}
          </span>
        ) : (
          <>
            <button className="btn" onClick={onClose}>
              {t("Later")}
            </button>
            <button className="btn" onClick={() => openUrl(info.htmlUrl)}>
              {t("Release Notes")}
            </button>
            {info.downloadUrl && (
              <button className="btn btn-primary" onClick={install}>
                {t("Install and Restart")}
              </button>
            )}
          </>
        )
      }
    >
      <div className="space-y-3">
        <div>
          <div className="text-[13px]">
            {t("A new version is available")}:{" "}
            <span className="font-semibold">v{info.version}</span>
          </div>
        </div>

        {installing && (
          <div className="space-y-1">
            <div className="h-2 overflow-hidden rounded-full bg-black/10 dark:bg-white/10">
              <div
                className="h-full bg-accent transition-all"
                style={{ width: `${percent ?? 0}%` }}
              />
            </div>
            <div className="flex justify-between text-[11px] text-neutral-500">
              <span>{t("Downloading...")}</span>
              {progress && <span>{formatBytes(progress.downloaded)} / {formatBytes(progress.total)}</span>}
            </div>
          </div>
        )}

        {error && (
          <div className="rounded-md border border-red-300 bg-red-50 p-2 text-[11.5px] text-red-700 dark:border-red-800 dark:bg-red-950/30 dark:text-red-300">
            {error}
          </div>
        )}
      </div>
    </Modal>
  );
}

function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}
