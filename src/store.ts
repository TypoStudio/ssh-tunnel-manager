import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  ConnectionState,
  SSHConfigEntry,
  SSHTunnelConfig,
  Settings,
} from "./types";

interface StateUpdate {
  id: string;
  state: ConnectionState;
}

interface LogUpdate {
  id: string;
  chunk: string;
}

interface AppStore {
  tunnels: SSHTunnelConfig[];
  states: Record<string, ConnectionState>;
  logs: Record<string, string>;
  sshConfigEntries: SSHConfigEntry[];
  sshConfigFiles: string[];
  settings: Settings;

  init: () => Promise<void>;
  refreshTunnels: () => Promise<void>;
  addTunnel: (config: SSHTunnelConfig) => Promise<void>;
  updateTunnel: (config: SSHTunnelConfig) => Promise<void>;
  deleteTunnel: (id: string) => Promise<void>;

  connect: (id: string) => Promise<void>;
  disconnect: (id: string) => Promise<void>;
  disconnectAll: () => Promise<void>;
  toggle: (id: string) => Promise<void>;

  refreshSSHConfig: () => Promise<void>;
  saveSSHConfig: (entries: SSHConfigEntry[]) => Promise<void>;

  loadSettings: () => Promise<void>;
  updateSettings: (settings: Settings) => Promise<void>;
}

export const useStore = create<AppStore>((set, get) => ({
  tunnels: [],
  states: {},
  logs: {},
  sshConfigEntries: [],
  sshConfigFiles: [],
  settings: {
    launchAtLogin: false,
    openManagerOnLaunch: false,
    autoCheckForUpdates: true,
    language: "system",
  },

  async init() {
    await get().refreshTunnels();
    await get().refreshSSHConfig();
    await get().loadSettings();

    const states = await invoke<Record<string, ConnectionState>>("connection_states");
    set({ states });

    await listen<StateUpdate>("state-changed", (event) => {
      set((s) => ({ states: { ...s.states, [event.payload.id]: event.payload.state } }));
    });
    await listen<LogUpdate>("log-appended", (event) => {
      set((s) => ({
        logs: {
          ...s.logs,
          [event.payload.id]: (s.logs[event.payload.id] || "") + event.payload.chunk,
        },
      }));
    });
  },

  async refreshTunnels() {
    const tunnels = await invoke<SSHTunnelConfig[]>("list_tunnels");
    set({ tunnels });
  },

  async addTunnel(config) {
    await invoke("add_tunnel", { config });
    await get().refreshTunnels();
  },

  async updateTunnel(config) {
    await invoke("update_tunnel", { config });
    set((s) => ({
      tunnels: s.tunnels.map((t) => (t.id === config.id ? config : t)),
    }));
  },

  async deleteTunnel(id) {
    await invoke("delete_tunnel", { id });
    await get().refreshTunnels();
  },

  async connect(id) {
    await invoke("connect_tunnel", { id });
  },

  async disconnect(id) {
    await invoke("disconnect_tunnel", { id });
  },

  async disconnectAll() {
    await invoke("disconnect_all");
  },

  async toggle(id) {
    const state = get().states[id];
    if (state && (state.state === "connecting" || state.state === "connected")) {
      await get().disconnect(id);
    } else {
      await get().connect(id);
    }
  },

  async refreshSSHConfig() {
    const entries = await invoke<SSHConfigEntry[]>("ssh_config_list");
    const files = await invoke<string[]>("ssh_config_files");
    set({ sshConfigEntries: entries, sshConfigFiles: files });
  },

  async saveSSHConfig(entries) {
    await invoke("ssh_config_save", { entries });
    set({ sshConfigEntries: entries });
  },

  async loadSettings() {
    const settings = await invoke<Settings>("get_settings");
    set({ settings });
  },

  async updateSettings(settings) {
    await invoke("set_settings", { settings });
    set({ settings });
  },
}));
