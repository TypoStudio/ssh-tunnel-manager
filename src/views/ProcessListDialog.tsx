import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { useStore } from "../store";
import { isActive, stateColorClass, stateLabel } from "../types";
import { Modal } from "./Modal";

interface PortOwner {
  port: number;
  pid: number;
  name: string;
}

export function ProcessListDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const tunnels = useStore((s) => s.tunnels);
  const states = useStore((s) => s.states);
  const disconnect = useStore((s) => s.disconnect);
  const disconnectAll = useStore((s) => s.disconnectAll);

  const running = tunnels.filter((t) => isActive(states[t.id]));
  const [owners, setOwners] = useState<PortOwner[]>([]);

  useEffect(() => {
    const load = () => {
      invoke<PortOwner[]>("find_port_owners").then(setOwners).catch(() => {});
    };
    load();
    const handle = setInterval(load, 2000);
    return () => clearInterval(handle);
  }, []);

  return (
    <Modal
      title={t("Processes")}
      onClose={onClose}
      width="w-[560px]"
      footer={
        <>
          <button
            className="btn btn-danger"
            onClick={disconnectAll}
            disabled={running.length === 0}
          >
            {t("Disconnect All")}
          </button>
          <button className="btn" onClick={onClose}>
            {t("Close")}
          </button>
        </>
      }
    >
      <div className="space-y-5">
        <Section title={t("Running Tunnels")} count={running.length}>
          {running.length === 0 ? (
            <Empty text={t("Disconnected")} />
          ) : (
            <div className="space-y-1.5">
              {running.map((tunnel) => {
                const state = states[tunnel.id] ?? { state: "disconnected" as const };
                return (
                  <div
                    key={tunnel.id}
                    className="flex items-center gap-3 rounded-md border border-[var(--c-border)] bg-[var(--c-surface)] px-3 py-2"
                  >
                    <span className={`status-dot ${stateColorClass(state)}`} />
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-[12.5px] font-medium">
                        {tunnel.name || tunnel.host}
                      </div>
                      <div className="truncate text-[11px] text-neutral-500">
                        {tunnel.username}@{tunnel.host} · {stateLabel(state, t)}
                      </div>
                    </div>
                    <button
                      className="btn btn-danger"
                      onClick={() => disconnect(tunnel.id)}
                    >
                      {t("Terminate")}
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </Section>

        <Section title={t("Port Owners")} count={owners.length}>
          {owners.length === 0 ? (
            <Empty text="—" />
          ) : (
            <div className="overflow-hidden rounded-md border border-[var(--c-border)]">
              <table className="w-full text-left text-[12px]">
                <thead className="bg-black/[0.03] dark:bg-white/[0.03]">
                  <tr>
                    <Th>{t("Port")}</Th>
                    <Th>PID</Th>
                    <Th>{t("Name")}</Th>
                    <Th>{""}</Th>
                  </tr>
                </thead>
                <tbody>
                  {owners.map((o) => (
                    <tr
                      key={`${o.port}-${o.pid}`}
                      className="border-t border-[var(--c-border)] bg-[var(--c-surface)]"
                    >
                      <Td className="font-mono">{o.port}</Td>
                      <Td className="font-mono text-neutral-500">{o.pid}</Td>
                      <Td>{o.name}</Td>
                      <Td className="text-right">
                        <button
                          className="btn btn-danger !px-2 !py-[3px] !text-[11px]"
                          onClick={async () => {
                            try {
                              await invoke("kill_process", { pid: o.pid });
                              setOwners((prev) =>
                                prev.filter((p) => !(p.pid === o.pid && p.port === o.port)),
                              );
                            } catch (e) {
                              alert(String(e));
                            }
                          }}
                        >
                          {t("Terminate")}
                        </button>
                      </Td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Section>
      </div>
    </Modal>
  );
}

function Section({
  title,
  count,
  children,
}: {
  title: string;
  count: number;
  children: React.ReactNode;
}) {
  return (
    <section>
      <div className="mb-2 flex items-center gap-2">
        <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-500">
          {title}
        </div>
        <span className="chip">{count}</span>
      </div>
      {children}
    </section>
  );
}

function Empty({ text }: { text: string }) {
  return (
    <div className="rounded-md border border-dashed border-[var(--c-border)] py-5 text-center text-[12px] text-neutral-500">
      {text}
    </div>
  );
}

function Th({ children }: { children: React.ReactNode }) {
  return (
    <th className="px-3 py-1.5 text-[11px] font-semibold uppercase tracking-wider text-neutral-500">
      {children}
    </th>
  );
}

function Td({ children, className = "" }: { children: React.ReactNode; className?: string }) {
  return <td className={`px-3 py-1.5 ${className}`}>{children}</td>;
}
