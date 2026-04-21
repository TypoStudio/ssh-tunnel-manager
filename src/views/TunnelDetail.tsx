import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useStore } from "../store";
import type { AuthMethod, SSHTunnelConfig } from "../types";
import { isActive, stateColorClass, stateLabel } from "../types";
import { TunnelEntryEditor } from "./TunnelEntryEditor";
import {
  IconAlert,
  IconFolder,
  IconLog,
  IconPlay,
  IconPlus,
  IconShare,
  IconStop,
  IconTerminal,
  IconTrash,
} from "../icons";

export function TunnelDetail({ id, onDelete }: { id: string; onDelete: () => void }) {
  const { t } = useTranslation();
  const tunnels = useStore((s) => s.tunnels);
  const updateTunnel = useStore((s) => s.updateTunnel);
  const deleteTunnel = useStore((s) => s.deleteTunnel);
  const states = useStore((s) => s.states);
  const logs = useStore((s) => s.logs);
  const toggle = useStore((s) => s.toggle);

  const config = useMemo(() => tunnels.find((c) => c.id === id), [tunnels, id]);
  const [draft, setDraft] = useState<SSHTunnelConfig | null>(config ?? null);
  const [showLog, setShowLog] = useState(false);
  const [portConflicts, setPortConflicts] = useState<number[]>([]);
  const [copiedKind, setCopiedKind] = useState<"url" | "cli" | null>(null);

  useEffect(() => {
    setDraft(config ?? null);
  }, [config?.id]);

  useEffect(() => {
    if (!draft) return;
    const handle = setTimeout(() => {
      updateTunnel(draft);
    }, 200);
    return () => clearTimeout(handle);
  }, [draft, updateTunnel]);

  const state = states[id] ?? { state: "disconnected" };
  const activeNow = isActive(state);

  useEffect(() => {
    if (!id) return;
    if (activeNow) {
      setPortConflicts([]);
      return;
    }
    invoke<number[]>("check_port_conflicts", { id })
      .then(setPortConflicts)
      .catch(() => {});
  }, [id, draft?.tunnels, activeNow]);

  if (!draft) return null;

  const active = activeNow;
  const log = logs[id] ?? "";

  const update = <K extends keyof SSHTunnelConfig>(key: K, value: SSHTunnelConfig[K]) => {
    setDraft({ ...draft, [key]: value });
  };

  const onDelete_ = async () => {
    await deleteTunnel(id);
    onDelete();
  };

  const pickIdentityFile = async () => {
    const path = await openDialog({ multiple: false, directory: false });
    if (typeof path === "string") update("identityFile", path);
  };

  const copyCli = async () => {
    const cli = await invoke<string>("share_cli", { config: draft });
    await navigator.clipboard.writeText(cli);
    setCopiedKind("cli");
    setTimeout(() => setCopiedKind(null), 1400);
  };

  const copyUrl = async () => {
    const url = await invoke<string>("share_encode", { config: draft });
    await navigator.clipboard.writeText(url);
    setCopiedKind("url");
    setTimeout(() => setCopiedKind(null), 1400);
  };

  return (
    <div className="flex h-full flex-col">
      <div className="titlebar !h-12 !px-4">
        <span className={`status-dot ${stateColorClass(state)}`} />
        <div className="flex min-w-0 flex-1 flex-col">
          <div className="truncate text-[13px] font-semibold">
            {draft.name || draft.host || t("New Tunnel")}
          </div>
          <div className="truncate text-[11px] text-neutral-500 dark:text-neutral-400">
            {stateLabel(state, t)}
          </div>
        </div>
        <button
          className="btn-ghost"
          onClick={() => setShowLog((v) => !v)}
          title={t("Log")}
        >
          <IconLog />
          <span>{t("Log")}</span>
        </button>
        <button className="btn-ghost" onClick={copyUrl}>
          <IconShare />
          <span>{copiedKind === "url" ? t("Copied!") : t("Share")}</span>
        </button>
        <button className="btn-ghost" onClick={copyCli}>
          <IconTerminal />
          <span>{copiedKind === "cli" ? t("Copied!") : t("Export CLI")}</span>
        </button>
        <button
          className={active ? "btn btn-danger" : "btn btn-primary"}
          onClick={() => toggle(id)}
        >
          {active ? <IconStop /> : <IconPlay />}
          <span>{active ? t("Disconnect") : t("Connect")}</span>
        </button>
      </div>

      <div className="flex flex-1 overflow-hidden">
        <div className="flex-1 overflow-auto scrollbar-thin">
          <div className="min-w-[560px] space-y-4 p-5">
            {portConflicts.length > 0 && (
              <div className="flex items-start gap-2 rounded-lg border border-amber-300/60 bg-amber-50 px-3 py-2 text-xs text-amber-900 dark:border-amber-700/50 dark:bg-amber-900/20 dark:text-amber-200">
                <IconAlert />
                <div>
                  <div className="font-medium">{t("Port conflict on local port")}</div>
                  <div className="text-amber-700 dark:text-amber-300">
                    {portConflicts.join(", ")}
                  </div>
                </div>
              </div>
            )}

            <Section title={t("Connection")}>
              <div className="grid grid-cols-12 gap-3">
                <Field label={t("Name")} className="col-span-6">
                  <input
                    className="input"
                    value={draft.name}
                    onChange={(e) => update("name", e.target.value)}
                  />
                </Field>
                <Field label={t("Host")} className="col-span-4">
                  <input
                    className="input"
                    value={draft.host}
                    onChange={(e) => update("host", e.target.value)}
                  />
                </Field>
                <Field label={t("Port")} className="col-span-2">
                  <input
                    className="input"
                    type="number"
                    value={draft.port}
                    onChange={(e) => update("port", Number(e.target.value) || 22)}
                  />
                </Field>
                <Field label={t("Username")} className="col-span-6">
                  <input
                    className="input"
                    value={draft.username}
                    onChange={(e) => update("username", e.target.value)}
                  />
                </Field>
                <Field label={t("Auth Method")} className="col-span-6">
                  <select
                    className="select"
                    value={draft.authMethod}
                    onChange={(e) => update("authMethod", e.target.value as AuthMethod)}
                  >
                    <option value="identityFile">{t("Identity File")}</option>
                    <option value="password">{t("Password")}</option>
                  </select>
                </Field>
                {draft.authMethod === "identityFile" ? (
                  <Field label={t("Identity File")} className="col-span-12">
                    <div className="flex gap-1.5">
                      <input
                        className="input"
                        value={draft.identityFile}
                        onChange={(e) => update("identityFile", e.target.value)}
                        placeholder="~/.ssh/id_ed25519"
                      />
                      <button className="btn" onClick={pickIdentityFile}>
                        <IconFolder />
                      </button>
                    </div>
                  </Field>
                ) : (
                  <div className="col-span-12">
                    <PasswordField id={id} />
                  </div>
                )}
              </div>
            </Section>

            <Section
              title={t("Tunnel Entries")}
              action={
                <button
                  className="btn"
                  onClick={() =>
                    update("tunnels", [
                      ...draft.tunnels,
                      {
                        id: crypto.randomUUID(),
                        type: "local",
                        localPort: 0,
                        remoteHost: "localhost",
                        remotePort: 0,
                        bindAddress: "",
                      },
                    ])
                  }
                >
                  <IconPlus />
                  {t("Add")}
                </button>
              }
            >
              {draft.tunnels.length === 0 ? (
                <div className="py-6 text-center text-xs text-neutral-500">
                  —
                </div>
              ) : (
                <div className="space-y-2">
                  {draft.tunnels.map((entry) => (
                    <TunnelEntryEditor
                      key={entry.id}
                      entry={entry}
                      onChange={(next) =>
                        update(
                          "tunnels",
                          draft.tunnels.map((e) => (e.id === entry.id ? next : e)),
                        )
                      }
                      onRemove={() =>
                        update(
                          "tunnels",
                          draft.tunnels.filter((e) => e.id !== entry.id),
                        )
                      }
                    />
                  ))}
                </div>
              )}
            </Section>

            <Section title={t("Options")}>
              <div className="grid grid-cols-2 gap-2">
                <Toggle
                  label={t("Auto Connect")}
                  checked={draft.autoConnect}
                  onChange={(v) => update("autoConnect", v)}
                />
                <Toggle
                  label={t("Auto Reconnect")}
                  checked={draft.autoReconnect}
                  onChange={(v) => update("autoReconnect", v)}
                />
                <Toggle
                  label={t("Disconnect on Quit")}
                  checked={draft.disconnectOnQuit}
                  onChange={(v) => update("disconnectOnQuit", v)}
                />
              </div>
              <div className="mt-3">
                <Field label={t("Additional Args")}>
                  <input
                    className="input font-mono"
                    value={draft.additionalArgs}
                    onChange={(e) => update("additionalArgs", e.target.value)}
                    placeholder="-o ConnectTimeout=10"
                  />
                </Field>
              </div>
            </Section>

            <div className="flex justify-end pt-2">
              <button className="btn-ghost text-red-500 hover:text-red-600" onClick={onDelete_}>
                <IconTrash />
                {t("Delete")}
              </button>
            </div>
          </div>
        </div>

        {showLog && <LogPanel log={log} onClose={() => setShowLog(false)} />}
      </div>
    </div>
  );
}

function Section({
  title,
  action,
  children,
}: {
  title: string;
  action?: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <div className="card overflow-hidden">
      <div className="flex items-center justify-between border-b border-[var(--c-border)] px-4 py-2">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-500 dark:text-neutral-400">
          {title}
        </div>
        {action}
      </div>
      <div className="p-4">{children}</div>
    </div>
  );
}

function Field({
  label,
  children,
  className = "",
}: {
  label: string;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <div className={`field ${className}`}>
      <div className="label">{label}</div>
      {children}
    </div>
  );
}

function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label className="flex cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 hover:bg-black/5 dark:hover:bg-white/5">
      <span
        className={`relative inline-flex h-[18px] w-[30px] shrink-0 rounded-full transition ${
          checked ? "bg-accent" : "bg-neutral-300 dark:bg-neutral-700"
        }`}
      >
        <span
          className={`absolute top-0.5 h-[14px] w-[14px] rounded-full bg-white shadow transition-all ${
            checked ? "left-[14px]" : "left-0.5"
          }`}
        />
      </span>
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="sr-only"
      />
      <span className="text-[12.5px]">{label}</span>
    </label>
  );
}

function LogPanel({ log, onClose }: { log: string; onClose: () => void }) {
  const { t } = useTranslation();
  const ref = useRef<HTMLPreElement>(null);

  useLayoutEffect(() => {
    if (ref.current) ref.current.scrollTop = ref.current.scrollHeight;
  }, [log]);

  return (
    <aside className="flex w-[380px] shrink-0 flex-col border-l border-[var(--c-border)] bg-[var(--c-surface)]">
      <div className="flex h-9 items-center justify-between border-b border-[var(--c-border)] px-3">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-500">
          {t("Log")}
        </div>
        <button className="btn-icon" onClick={onClose}>
          ×
        </button>
      </div>
      <pre
        ref={ref}
        className="flex-1 overflow-auto scrollbar-thin whitespace-pre-wrap break-all p-3 font-mono text-[11px] leading-snug text-neutral-600 dark:text-neutral-300"
      >
        {log || "—"}
      </pre>
    </aside>
  );
}

function PasswordField({ id }: { id: string }) {
  const { t } = useTranslation();
  const [has, setHas] = useState(false);
  const [password, setPassword] = useState("");

  useEffect(() => {
    invoke<boolean>("has_password", { id }).then(setHas);
  }, [id]);

  const save = async () => {
    await invoke("save_password", { id, password });
    setHas(true);
    setPassword("");
  };

  const clear = async () => {
    await invoke("delete_password", { id });
    setHas(false);
  };

  return (
    <div className="field">
      <div className="label">{t("Password")}</div>
      <div className="flex gap-1.5">
        <input
          className="input"
          type="password"
          value={password}
          placeholder={has ? "••••••••" : ""}
          onChange={(e) => setPassword(e.target.value)}
        />
        <button className="btn" onClick={save} disabled={!password}>
          {t("Save")}
        </button>
        {has && (
          <button className="btn" onClick={clear}>
            <IconTrash />
          </button>
        )}
      </div>
    </div>
  );
}
