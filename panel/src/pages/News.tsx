import { useEffect, useState } from "react";
import type { ReactNode } from "react";
import { Plus, Trash2, Pencil, Star } from "lucide-react";
import { api, type NewsDto, ApiError } from "../lib/api";

const EMPTY: Partial<NewsDto> = { title: "", excerpt: "", body: "", featured: false };

export function News() {
  const [news, setNews] = useState<NewsDto[]>([]);
  const [editing, setEditing] = useState<Partial<NewsDto> | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function reload() {
    setNews(await api.listNews());
  }

  useEffect(() => {
    reload().catch(() => {});
  }, []);

  async function handleSave() {
    if (!editing) return;
    setError(null);
    try {
      if (editing.id) await api.updateNews(editing.id, editing);
      else await api.createNews(editing);
      setEditing(null);
      await reload();
    } catch (e) {
      setError(e instanceof ApiError ? e.message : "error guardando");
    }
  }

  async function handleDelete(id: string) {
    if (!confirm("Eliminar esta noticia?")) return;
    await api.deleteNews(id);
    await reload();
  }

  return (
    <div>
      <div className="mb-6 flex items-center justify-between">
        <h1 className="text-2xl font-semibold text-white">Noticias</h1>
        <button
          onClick={() => setEditing(EMPTY)}
          className="flex items-center gap-2 rounded-lg bg-gradient-to-r from-eclipse-orange to-eclipse-rose px-4 py-2 text-sm font-semibold text-black"
        >
          <Plus size={16} /> Nueva noticia
        </button>
      </div>

      <div className="grid gap-3">
        {news.map((n) => (
          <div key={n.id} className="flex items-start justify-between rounded-xl border border-eclipse-border bg-eclipse-surface p-4">
            <div>
              <div className="flex items-center gap-2">
                {n.featured && <Star size={13} className="text-eclipse-rose" />}
                <h3 className="font-medium text-white">{n.title}</h3>
              </div>
              <p className="mt-1 text-xs text-zinc-500">{n.excerpt}</p>
              <p className="mt-1 text-[11px] text-zinc-600">
                {new Date(n.published_at).toLocaleString()}
              </p>
            </div>
            <div className="flex gap-2">
              <button onClick={() => setEditing(n)} className="text-zinc-400 hover:text-white">
                <Pencil size={15} />
              </button>
              <button onClick={() => handleDelete(n.id)} className="text-zinc-400 hover:text-red-400">
                <Trash2 size={15} />
              </button>
            </div>
          </div>
        ))}
      </div>

      {editing && (
        <div className="fixed inset-0 flex items-center justify-center bg-black/60 p-4">
          <div className="w-full max-w-lg rounded-2xl border border-eclipse-border bg-eclipse-surface p-6">
            <h2 className="mb-4 text-lg font-semibold text-white">
              {editing.id ? "Editar noticia" : "Nueva noticia"}
            </h2>

            <Field label="Titulo">
              <input
                value={editing.title ?? ""}
                onChange={(e) => setEditing({ ...editing, title: e.target.value })}
                className="input"
              />
            </Field>
            <Field label="Resumen" className="mt-3">
              <input
                value={editing.excerpt ?? ""}
                onChange={(e) => setEditing({ ...editing, excerpt: e.target.value })}
                className="input"
              />
            </Field>
            <Field label="Contenido" className="mt-3">
              <textarea
                value={editing.body ?? ""}
                onChange={(e) => setEditing({ ...editing, body: e.target.value })}
                className="input h-24"
              />
            </Field>
            <label className="mt-3 flex items-center gap-2 text-xs text-zinc-400">
              <input
                type="checkbox"
                checked={editing.featured ?? false}
                onChange={(e) => setEditing({ ...editing, featured: e.target.checked })}
              />
              Destacada en inicio
            </label>

            {error && <p className="mt-3 text-xs text-red-400">{error}</p>}

            <div className="mt-5 flex justify-end gap-2">
              <button onClick={() => setEditing(null)} className="rounded-lg px-4 py-2 text-sm text-zinc-400 hover:text-white">
                Cancelar
              </button>
              <button
                onClick={handleSave}
                className="rounded-lg bg-gradient-to-r from-eclipse-orange to-eclipse-rose px-4 py-2 text-sm font-semibold text-black"
              >
                Guardar
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function Field({ label, children, className }: { label: string; children: ReactNode; className?: string }) {
  return (
    <label className={`block text-xs text-zinc-400 ${className ?? ""}`}>
      {label}
      <div className="mt-1">{children}</div>
    </label>
  );
}
