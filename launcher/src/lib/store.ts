import { create } from "zustand";
import type { Instance, DownloadTask } from "./types";
import { tauriApi } from "./tauri";

export type NavSection = "home" | "skins" | "instances" | "settings";

interface AppState {
  nav: NavSection;
  setNav: (nav: NavSection) => void;

  instances: Instance[];
  instancesLoading: boolean;
  instancesError: string | null;
  loadInstances: () => Promise<void>;

  selectedInstanceId: string | null;
  selectInstance: (id: string) => void;
  selectedInstance: () => Instance | undefined;

  tasks: Record<string, DownloadTask>;
  setTaskProgress: (instanceId: string, task: DownloadTask) => void;

  musicMuted: boolean;
  videosEnabled: boolean;
  volume: number;
  toggleMusic: () => void;
  toggleVideos: () => void;
  setVolume: (v: number) => void;
}

export const useAppStore = create<AppState>((set, get) => ({
  nav: "home",
  setNav: (nav) => set({ nav }),

  instances: [],
  instancesLoading: false,
  instancesError: null,
  loadInstances: async () => {
    set({ instancesLoading: true, instancesError: null });
    try {
      const instances = await tauriApi.syncInstances();
      set((s) => ({
        instances,
        instancesLoading: false,
        selectedInstanceId: s.selectedInstanceId ?? instances[0]?.id ?? null,
      }));
    } catch (syncError) {
      try {
        const instances = await tauriApi.listInstances();
        set((s) => ({
          instances,
          instancesLoading: false,
          instancesError: `Sin conexion al backend, mostrando copia local. (${syncError})`,
          selectedInstanceId: s.selectedInstanceId ?? instances[0]?.id ?? null,
        }));
      } catch (localError) {
        set({ instancesLoading: false, instancesError: String(localError) });
      }
    }
  },

  selectedInstanceId: null,
  selectInstance: (id) => set({ selectedInstanceId: id }),
  selectedInstance: () => get().instances.find((i) => i.id === get().selectedInstanceId),

  tasks: {},
  setTaskProgress: (instanceId, task) =>
    set((s) => ({ tasks: { ...s.tasks, [instanceId]: task } })),

  musicMuted: false,
  videosEnabled: true,
  volume: 0.4,
  toggleMusic: () => set((s) => ({ musicMuted: !s.musicMuted })),
  toggleVideos: () => set((s) => ({ videosEnabled: !s.videosEnabled })),
  setVolume: (v) => set({ volume: v }),
}));
