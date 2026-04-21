import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useStore } from "../store";
import { emptyConfig, isActive, stateColorClass } from "../types";
import { TunnelDetail } from "./TunnelDetail";
import { IconPlay, IconPlus, IconStop } from "../icons";
import tunnelOff from "../assets/tunnel-off.svg?raw";
import tunnelOn from "../assets/tunnel-on.svg?raw";
import { SvgIcon } from "../components/SvgIcon";

export function TunnelsPane() {
  const { t } = useTranslation();
  const tunnels = useStore((s) => s.tunnels);
  const states = useStore((s) => s.states);
  const addTunnel = useStore((s) => s.addTunnel);
  const toggle = useStore((s) => s.toggle);
  const [selected, setSelected] = useState<string | null>(null);

  const onAdd = async () => {
    const config = emptyConfig();
    config.name = "New Tunnel";
    await addTunnel(config);
    setSelected(config.id);
  };

  return (
    <div className="flex h-full">
      <aside className="sidebar flex w-[260px] flex-col">
        <div className="flex h-9 shrink-0 items-center justify-between px-3">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-500 dark:text-neutral-400">
            {t("Tunnels")}
          </div>
          <button className="btn-icon" onClick={onAdd} title={t("New Tunnel")}>
            <IconPlus />
          </button>
        </div>
        <div className="flex-1 overflow-auto scrollbar-thin px-2 pb-2">
          {tunnels.length === 0 ? (
            <EmptyState />
          ) : (
            tunnels.map((tunnel) => {
              const state = states[tunnel.id] ?? { state: "disconnected" };
              const active = isActive(state);
              return (
                <div
                  key={tunnel.id}
                  className={`row-item ${selected === tunnel.id ? "is-selected" : ""}`}
                  onClick={() => setSelected(tunnel.id)}
                  onDoubleClick={() => toggle(tunnel.id)}
                >
                  <button
                    className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-full transition ${
                      active
                        ? "bg-red-500/10 text-red-600 hover:bg-red-500/20 dark:text-red-400"
                        : "bg-green-500/10 text-green-600 hover:bg-green-500/20 dark:text-green-400"
                    }`}
                    onClick={(e) => {
                      e.stopPropagation();
                      toggle(tunnel.id);
                    }}
                    title={active ? t("Disconnect") : t("Connect")}
                  >
                    {active ? <IconStop width={10} height={10} /> : <IconPlay width={10} height={10} />}
                  </button>
                  <div className="min-w-0 flex-1">
                    <div className="truncate text-[13px] font-medium">
                      {tunnel.name || tunnel.host || "—"}
                    </div>
                    <div className="truncate text-[11.5px] text-neutral-500 dark:text-neutral-400">
                      {tunnel.username ? `${tunnel.username}@` : ""}
                      {tunnel.host || "—"}
                      {tunnel.port && tunnel.port !== 22 ? `:${tunnel.port}` : ""}
                    </div>
                  </div>
                  <span className={`status-dot ${stateColorClass(state)}`} />
                </div>
              );
            })
          )}
        </div>
      </aside>
      <section className="flex-1 overflow-hidden bg-[var(--c-app)]">
        {selected ? (
          <TunnelDetail id={selected} onDelete={() => setSelected(null)} />
        ) : (
          <SelectPrompt />
        )}
      </section>
    </div>
  );
}

function EmptyState() {
  const { t } = useTranslation();
  return (
    <div className="mt-8 flex flex-col items-center gap-2 px-4 text-center text-neutral-400 dark:text-neutral-500">
      <SvgIcon svg={tunnelOff} size={40} />
      <div className="text-xs">
        {t("No tunnels. Add one to get started.")}
      </div>
    </div>
  );
}

function SelectPrompt() {
  const { t } = useTranslation();
  const states = useStore((s) => s.states);
  const anyActive = Object.values(states).some(
    (s) => s.state === "connected" || s.state === "connecting",
  );
  return (
    <div className="flex h-full flex-col items-center justify-center gap-4 text-neutral-400 dark:text-neutral-500">
      <SvgIcon svg={anyActive ? tunnelOn : tunnelOff} size={96} />
      <div className="text-[13px]">{t("Select a tunnel")}</div>
    </div>
  );
}
