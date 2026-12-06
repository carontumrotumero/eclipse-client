export type InstanceStatus =
  | "up_to_date"
  | "update_available"
  | "downloading"
  | "installing"
  | "repairing"
  | "error"
  | "not_installed"
  | "suspended"
  | "maintenance";

export interface InstanceLoader {
  kind: "fabric" | "forge" | "neoforge" | "quilt" | "vanilla";
  version: string;
}

export interface NewsItem {
  id: string;
  instanceId?: string;
  title: string;
  excerpt: string;
  imageUrl?: string;
  publishedAt: string;
  featured?: boolean;
  link?: string;
}

export interface Instance {
  id: string;
  slug: string;
  name: string;
  tagline: string;
  description: string;
  logoUrl: string;
  backgroundUrl: string;
  backgroundVideoUrl?: string;
  minecraftVersion: string;
  loader: InstanceLoader;
  modpackVersion: string;
  modCount?: number;
  javaVersion: number;
  recommendedMemoryMb: number;
  downloadSizeBytes: number;
  status: InstanceStatus;
  availability: "active" | "maintenance" | "suspended";
  progress?: number;
  favorite?: boolean;
}

export interface AccountSummary {
  id: string;
  username: string;
  kind: "premium" | "non_premium";
  avatarUrl?: string;
}

export interface DownloadTask {
  instanceId: string;
  phase: "checking" | "downloading" | "verifying" | "extracting" | "done" | "error";
  progress: number;
  downloadedBytes: number;
  totalBytes: number;
  speedBytesPerSec?: number;
  message?: string;
}

export interface JavaInstallation {
  path: string;
  version?: string;
}
