import { useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { useStore } from "../store";
import type { SSHTunnelConfig } from "../types";
import { Modal } from "./Modal";

export function ImportDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const addTunnel = useStore((s) => s.addTunnel);
  const [input, setInput] = useState("");
  const [error, setError] = useState("");

  const onImport = async () => {
    try {
      const decoded = await invoke<SSHTunnelConfig | null>("share_decode", { input });
      if (!decoded) {
        setError(t("Invalid URL"));
        return;
      }
      await addTunnel(decoded);
      onClose();
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <Modal
      title={t("Import")}
      onClose={onClose}
      footer={
        <>
          <button className="btn" onClick={onClose}>
            {t("Cancel")}
          </button>
          <button className="btn btn-primary" onClick={onImport} disabled={!input.trim()}>
            {t("Import")}
          </button>
        </>
      }
    >
      <div className="space-y-2">
        <textarea
          className="input h-40 resize-none font-mono text-xs"
          placeholder={t("Paste sshtunnel:// URL")}
          value={input}
          onChange={(e) => {
            setInput(e.target.value);
            setError("");
          }}
        />
        {error && <div className="text-xs text-red-500">{error}</div>}
      </div>
    </Modal>
  );
}
