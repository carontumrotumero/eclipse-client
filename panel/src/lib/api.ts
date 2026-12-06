const BASE_URL = import.meta.env.VITE_API_URL ?? "http://localhost:8787";

function getToken(): string | null {
  return localStorage.getItem("eclipse_admin_token");
}

export function setToken(token: string | null) {
  if (token) localStorage.setItem("eclipse_admin_token", token);
  else localStorage.removeItem("eclipse_admin_token");
}

export class ApiError extends Error {}

async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
  const token = getToken();
  const res = await fetch(`${BASE_URL}${path}`, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...options.headers,
    },
  });

  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: res.statusText }));
    throw new ApiError(body.error ?? `error ${res.status}`);
  }

  if (res.status === 204) return undefined as T;
  return res.json() as Promise<T>;
}

export const api = {
  adminLogin: (username: string, password: string) =>
    request<{ token: string; account_id: string }>("/api/admin/login", {
      method: "POST",
      body: JSON.stringify({ username, password }),
    }),

  summary: () => request<Record<string, number>>("/api/admin/summary"),

  listInstances: () => request<InstanceDto[]>("/api/admin/instances"),
  createInstance: (body: Partial<InstanceDto>) =>
    request<InstanceDto>("/api/admin/instances", { method: "POST", body: JSON.stringify(body) }),
  updateInstance: (id: string, body: Partial<InstanceDto>) =>
    request<InstanceDto>(`/api/admin/instances/${id}`, { method: "PUT", body: JSON.stringify(body) }),
  deleteInstance: (id: string) => request(`/api/admin/instances/${id}`, { method: "DELETE" }),
  publishManifest: (id: string, manifest: unknown) =>
    request(`/api/admin/instances/${id}/manifest`, { method: "PUT", body: JSON.stringify({ manifest }) }),

  listNews: () => request<NewsDto[]>("/api/admin/news"),
  createNews: (body: Partial<NewsDto>) =>
    request<NewsDto>("/api/admin/news", { method: "POST", body: JSON.stringify(body) }),
  updateNews: (id: string, body: Partial<NewsDto>) =>
    request<NewsDto>(`/api/admin/news/${id}`, { method: "PUT", body: JSON.stringify(body) }),
  deleteNews: (id: string) => request(`/api/admin/news/${id}`, { method: "DELETE" }),

  listEacAlerts: () => request<EacAlertDto[]>("/api/admin/eac/alerts"),
  reviewEacAlert: (id: string, body: { result?: string; admin_notes?: string }) =>
    request(`/api/admin/eac/alerts/${id}`, { method: "PATCH", body: JSON.stringify(body) }),
};

export interface InstanceDto {
  id: string;
  slug: string;
  name: string;
  tagline: string;
  description: string;
  logo_url: string;
  background_url: string;
  minecraft_version: string;
  loader: { kind: string; version: string };
  modpack_version: string;
  mod_count: number | null;
  java_version: number;
  recommended_memory_mb: number;
  download_size_bytes: number;
  availability: "active" | "maintenance" | "suspended";
  has_manifest: boolean;
}

export interface NewsDto {
  id: string;
  instance_id: string | null;
  title: string;
  excerpt: string;
  body: string;
  image_url: string;
  link: string | null;
  featured: boolean;
  published_at: string;
}

export interface EacAlertDto {
  id: string;
  account_id: string | null;
  instance_id: string;
  kind: string;
  detail: string;
  file_path: string | null;
  result: string;
  reviewed: boolean;
  admin_notes: string | null;
  created_at: string;
}
