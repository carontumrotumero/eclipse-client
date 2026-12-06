import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Instance, DownloadTask, JavaInstallation, InstanceLoader, InstanceStatus } from "./types";

export interface Settings {
  backend_url: string;
  music_muted: boolean;
  videos_enabled: boolean;
  volume: number;
}

interface RawInstanceMeta {
  id: string;
  slug: string;
  name: string;
  tagline: string;
  description: string;
  logo_url: string;
  background_url: string;
  minecraft_version: string;
  loader: InstanceLoader;
  modpack_version: string;
  mod_count: number | null;
  java_version: number;
  recommended_memory_mb: number;
  download_size_bytes: number;
  status: InstanceStatus;
  availability: Instance["availability"];
}

function mapInstance(raw: RawInstanceMeta): Instance {
  return {
    id: raw.id,
    slug: raw.slug,
    name: raw.name,
    tagline: raw.tagline,
    description: raw.description,
    logoUrl: raw.logo_url,
    backgroundUrl: raw.background_url,
    minecraftVersion: raw.minecraft_version,
    loader: raw.loader,
    modpackVersion: raw.modpack_version,
    modCount: raw.mod_count ?? undefined,
    javaVersion: raw.java_version,
    recommendedMemoryMb: raw.recommended_memory_mb,
    downloadSizeBytes: raw.download_size_bytes,
    status: raw.status,
    availability: raw.availability,
  };
}

export const tauriApi = {
  listInstances: async () => (await invoke<RawInstanceMeta[]>("list_instances")).map(mapInstance),
  syncInstances: async () => (await invoke<RawInstanceMeta[]>("sync_instances")).map(mapInstance),
  detectJava: () => invoke<JavaInstallation[]>("detect_java"),

  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),

  prepareLaunch: (instanceId: string) => invoke<void>("prepare_launch", { instanceId }),
  startInstall: (instanceId: string) => invoke<void>("start_install", { instanceId }),
  startRepair: (instanceId: string) => invoke<string[]>("start_repair", { instanceId }),
  launchInstance: (instanceId: string, javaPath: string, username?: string) =>
    invoke<number>("launch_instance", { req: { instance_id: instanceId, java_path: javaPath, username } }),

  clearCache: () => invoke<void>("clear_cache"),
  openLogsDir: () => invoke<void>("open_logs_dir"),
};

export function onInstallProgress(callback: (task: DownloadTask) => void) {
  return listen<RawInstallProgressEvent>("install-progress", (event) => {
    callback(mapInstallProgress(event.payload));
  });
}

interface RawInstallProgressEvent {
  instance_id: string;
  phase: "checking" | "downloading" | "verifying" | "extracting" | "done" | "error";
  progress: number;
  downloaded_bytes: number;
  total_bytes: number;
  message?: string | null;
}

function mapInstallProgress(raw: RawInstallProgressEvent): DownloadTask {
  return {
    instanceId: raw.instance_id,
    phase: raw.phase,
    progress: raw.progress,
    downloadedBytes: raw.downloaded_bytes,
    totalBytes: raw.total_bytes,
    message: raw.message ?? undefined,
  };
}
