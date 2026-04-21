import { useTranslation } from "react-i18next";
import type { TunnelEntry, TunnelType } from "../types";
import { IconTrash } from "../icons";

export function TunnelEntryEditor({
  entry,
  onChange,
  onRemove,
}: {
  entry: TunnelEntry;
  onChange: (entry: TunnelEntry) => void;
  onRemove: () => void;
}) {
  const { t } = useTranslation();
  const update = <K extends keyof TunnelEntry>(key: K, value: TunnelEntry[K]) => {
    onChange({ ...entry, [key]: value });
  };

  return (
    <div className="flex items-end gap-2 rounded-lg border border-[var(--c-border)] bg-[var(--c-app)] p-2">
      <div className="w-[110px] space-y-[5px]">
        <div className="label">{t("Type")}</div>
        <select
          className="select"
          value={entry.type}
          onChange={(e) => update("type", e.target.value as TunnelType)}
        >
          <option value="local">{t("Local (-L)")}</option>
          <option value="remote">{t("Remote (-R)")}</option>
          <option value="dynamic">{t("Dynamic (-D)")}</option>
        </select>
      </div>
      <div className="w-[88px] space-y-[5px]">
        <div className="label">{t("Local Port")}</div>
        <input
          className="input"
          type="number"
          value={entry.localPort || ""}
          onChange={(e) => update("localPort", Number(e.target.value) || 0)}
        />
      </div>
      {entry.type !== "dynamic" && (
        <>
          <div className="min-w-[120px] flex-1 space-y-[5px]">
            <div className="label">{t("Remote Host")}</div>
            <input
              className="input"
              value={entry.remoteHost}
              onChange={(e) => update("remoteHost", e.target.value)}
            />
          </div>
          <div className="w-[88px] space-y-[5px]">
            <div className="label">{t("Remote Port")}</div>
            <input
              className="input"
              type="number"
              value={entry.remotePort || ""}
              onChange={(e) => update("remotePort", Number(e.target.value) || 0)}
            />
          </div>
        </>
      )}
      <div className="w-[120px] space-y-[5px]">
        <div className="label">{t("Bind Address")}</div>
        <input
          className="input"
          value={entry.bindAddress}
          onChange={(e) => update("bindAddress", e.target.value)}
          placeholder="0.0.0.0"
        />
      </div>
      <button className="btn-icon text-red-500 hover:bg-red-500/10" onClick={onRemove}>
        <IconTrash />
      </button>
    </div>
  );
}
