import { create } from "zustand";
import type { Instance, DownloadTask } from "./types";
import { mockInstances } from "./mockData";

export type NavSection = "home" | "skins" | "instances" | "settings";

interface AppState {
  nav: NavSection;
  setNav: (nav: NavSection) => void;

  instances: Instance[];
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

  instances: mockInstances,
  selectedInstanceId: mockInstances[0]?.id ?? null,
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
