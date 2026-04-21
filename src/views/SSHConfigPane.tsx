import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useStore } from "../store";
import type { SSHConfigEntry } from "../types";
import { IconPlus, IconTrash } from "../icons";
import sshHost from "../assets/ssh-host.svg?raw";
import { SvgIcon } from "../components/SvgIcon";

const COMMON_KEYS = [
  "HostName", "User", "Port", "IdentityFile",
  "ProxyCommand", "ProxyJump", "ForwardAgent",
  "ServerAliveInterval", "ServerAliveCountMax",
];

export function SSHConfigPane() {
  const { t } = useTranslation();
  const entries = useStore((s) => s.sshConfigEntries);
  const files = useStore((s) => s.sshConfigFiles);
  const saveConfig = useStore((s) => s.saveSSHConfig);
  const [selected, setSelected] = useState<string | null>(null);

  const current = useMemo(
    () => entries.find((e) => e.id === selected) ?? null,
    [entries, selected],
  );

  const addHost = async () => {
    if (files.length === 0) return;
    const entry: SSHConfigEntry = {
      id: crypto.randomUUID(),
      host: "newhost",
      directives: [{ id: crypto.randomUUID(), key: "HostName", value: "" }],
      sourceFile: files[0],
      comment: "",
      commented: false,
    };
    await saveConfig([...entries, entry]);
    setSelected(entry.id);
  };

  const update = async (next: SSHConfigEntry) => {
    await saveConfig(entries.map((e) => (e.id === next.id ? next : e)));
  };

  const remove = async (id: string) => {
    await saveConfig(entries.filter((e) => e.id !== id));
    setSelected(null);
  };

  return (
    <div className="flex h-full">
      <aside className="sidebar flex w-[260px] flex-col">
        <div className="flex h-9 shrink-0 items-center justify-between px-3">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-500 dark:text-neutral-400">
            {t("Hosts")}
          </div>
          <button className="btn-icon" onClick={addHost} title={t("Add Host")}>
            <IconPlus />
          </button>
        </div>
        <div className="flex-1 overflow-auto scrollbar-thin px-2 pb-2">
          {entries.map((entry) => (
            <div
              key={entry.id}
              className={`row-item ${selected === entry.id ? "is-selected" : ""} ${
                entry.commented ? "opacity-50" : ""
              }`}
              onClick={() => setSelected(entry.id)}
            >
              <div className="min-w-0 flex-1">
                <div className="truncate text-[13px] font-medium">{entry.host}</div>
                <div className="truncate text-[11.5px] text-neutral-500 dark:text-neutral-400">
                  {entry.directives.find((d) => d.key.toLowerCase() === "hostname")?.value ?? "—"}
                </div>
              </div>
            </div>
          ))}
        </div>
      </aside>

      <section className="flex-1 overflow-auto bg-[var(--c-app)] scrollbar-thin">
        {current ? (
          <SSHConfigDetail
            entry={current}
            files={files}
            onChange={update}
            onRemove={() => remove(current.id)}
          />
        ) : (
          <div className="flex h-full flex-col items-center justify-center gap-4 text-neutral-400 dark:text-neutral-500">
            <SvgIcon svg={sshHost} size={96} />
            <div className="text-[13px]">{t("Select a host")}</div>
          </div>
        )}
      </section>
    </div>
  );
}

function SSHConfigDetail({
  entry,
  files,
  onChange,
  onRemove,
}: {
  entry: SSHConfigEntry;
  files: string[];
  onChange: (entry: SSHConfigEntry) => void;
  onRemove: () => void;
}) {
  const { t } = useTranslation();

  const setDirective = (key: string, value: string) => {
    const existing = entry.directives.find((d) => d.key.toLowerCase() === key.toLowerCase());
    let directives;
    if (existing) {
      directives =
        value === ""
          ? entry.directives.filter((d) => d.id !== existing.id)
          : entry.directives.map((d) =>
              d.id === existing.id ? { ...d, value } : d,
            );
    } else if (value !== "") {
      directives = [...entry.directives, { id: crypto.randomUUID(), key, value }];
    } else {
      directives = entry.directives;
    }
    onChange({ ...entry, directives });
  };

  const getVal = (key: string) =>
    entry.directives.find((d) => d.key.toLowerCase() === key.toLowerCase())?.value ?? "";

  const otherDirectives = entry.directives.filter(
    (d) => !COMMON_KEYS.some((k) => k.toLowerCase() === d.key.toLowerCase()),
  );

  const addDirective = () => {
    onChange({
      ...entry,
      directives: [
        ...entry.directives,
        { id: crypto.randomUUID(), key: "", value: "" },
      ],
    });
  };

  const updateDirective = (id: string, patch: Partial<{ key: string; value: string }>) => {
    onChange({
      ...entry,
      directives: entry.directives.map((d) => (d.id === id ? { ...d, ...patch } : d)),
    });
  };

  const removeDirective = (id: string) => {
    onChange({ ...entry, directives: entry.directives.filter((d) => d.id !== id) });
  };

  return (
    <div className="min-w-[560px] space-y-4 p-5">
      <div className="card flex items-center gap-2 p-3">
        <input
          className="input flex-1 !h-9 text-[15px] font-semibold"
          value={entry.host}
          onChange={(e) => onChange({ ...entry, host: e.target.value })}
        />
        <button
          className="btn"
          onClick={() => onChange({ ...entry, commented: !entry.commented })}
        >
          {t("Toggle Comment")}
        </button>
        <button className="btn-icon text-red-500 hover:bg-red-500/10" onClick={onRemove}>
          <IconTrash />
        </button>
      </div>

      <Section title={t("Common")}>
        <div className="grid grid-cols-2 gap-3">
          {COMMON_KEYS.map((key) => (
            <div key={key} className="field">
              <div className="label">{key}</div>
              <input
                className="input"
                value={getVal(key)}
                onChange={(e) => setDirective(key, e.target.value)}
              />
            </div>
          ))}
        </div>
      </Section>

      <Section
        title={t("Add Directive")}
        action={
          <button className="btn" onClick={addDirective}>
            <IconPlus />
            {t("Add")}
          </button>
        }
      >
        {otherDirectives.length === 0 ? (
          <div className="py-4 text-center text-xs text-neutral-500">—</div>
        ) : (
          <div className="space-y-1.5">
            {otherDirectives.map((d) => (
              <div key={d.id} className="flex gap-1.5">
                <input
                  className="input w-48"
                  value={d.key}
                  onChange={(e) => updateDirective(d.id, { key: e.target.value })}
                />
                <input
                  className="input flex-1"
                  value={d.value}
                  onChange={(e) => updateDirective(d.id, { value: e.target.value })}
                />
                <button
                  className="btn-icon text-red-500 hover:bg-red-500/10"
                  onClick={() => removeDirective(d.id)}
                >
                  <IconTrash />
                </button>
              </div>
            ))}
          </div>
        )}
      </Section>

      <Section title={t("Source File")}>
        <select
          className="select"
          value={entry.sourceFile}
          onChange={(e) => onChange({ ...entry, sourceFile: e.target.value })}
        >
          {files.map((f) => (
            <option key={f} value={f}>
              {f}
            </option>
          ))}
        </select>
      </Section>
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
