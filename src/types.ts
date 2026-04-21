export type TunnelType = "local" | "remote" | "dynamic";
export type AuthMethod = "identityFile" | "password";

export interface TunnelEntry {
  id: string;
  type: TunnelType;
  localPort: number;
  remoteHost: string;
  remotePort: number;
  bindAddress: string;
}

export interface SSHTunnelConfig {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  authMethod: AuthMethod;
  identityFile: string;
  tunnels: TunnelEntry[];
  autoConnect: boolean;
  disconnectOnQuit: boolean;
  autoReconnect: boolean;
  additionalArgs: string;
}

export type ConnectionState =
  | { state: "disconnected" }
  | { state: "connecting" }
  | { state: "connected" }
  | { state: "error"; message: string };

export interface SSHConfigDirective {
  id: string;
  key: string;
  value: string;
}

export interface SSHConfigEntry {
  id: string;
  host: string;
  directives: SSHConfigDirective[];
  sourceFile: string;
  comment: string;
  commented: boolean;
}

export interface Settings {
  launchAtLogin: boolean;
  openManagerOnLaunch: boolean;
  autoCheckForUpdates: boolean;
  language: string;
}

export interface UpdateInfo {
  version: string;
  htmlUrl: string;
  downloadUrl: string | null;
}

export const emptyConfig = (): SSHTunnelConfig => ({
  id: crypto.randomUUID(),
  name: "",
  host: "",
  port: 22,
  username: "",
  authMethod: "identityFile",
  identityFile: "",
  tunnels: [],
  autoConnect: false,
  disconnectOnQuit: true,
  autoReconnect: true,
  additionalArgs: "",
});

export const emptyEntry = (): TunnelEntry => ({
  id: crypto.randomUUID(),
  type: "local",
  localPort: 0,
  remoteHost: "localhost",
  remotePort: 0,
  bindAddress: "",
});

export function stateLabel(state: ConnectionState, t: (k: string) => string): string {
  switch (state.state) {
    case "disconnected": return t("Disconnected");
    case "connecting": return t("Connecting...");
    case "connected": return t("Connected");
    case "error": return `${t("Error")}: ${state.message}`;
  }
}

export function stateColorClass(state: ConnectionState): string {
  switch (state.state) {
    case "disconnected": return "bg-neutral-400";
    case "connecting": return "bg-yellow-400 animate-pulse";
    case "connected": return "bg-green-500";
    case "error": return "bg-red-500";
  }
}

export function isActive(state: ConnectionState | undefined): boolean {
  if (!state) return false;
  return state.state === "connecting" || state.state === "connected";
}
