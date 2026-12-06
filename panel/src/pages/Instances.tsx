import type { ReactNode } from "react";
import { useEffect, useState } from "react";
import { Plus, Trash2, Pencil, FileCode2 } from "lucide-react";
import { api, type InstanceDto, ApiError } from "../lib/api";

const EMPTY: Partial<InstanceDto> = {
  slug: "",
  name: "",
  tagline: "",
  description: "",
  minecraft_version: "",
  loader: { kind: "fabric", version: "" },
  modpack_version: "0.1.0",
  java_version: 17,
  recommended_memory_mb: 4096,
  availability: "active",
};

export function Instances() {
  const [instances, setInstances] = useState<InstanceDto[]>([]);
  const [editing, setEditing] = useState<Partial<InstanceDto> | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function reload() {
    setInstances(await api.listInstances());
  }

  useEffect(() => {
    reload().catch(() => {});
  }, []);

  async function handleSave() {
    if (!editing) return;
    setError(null);
    try {
      if (editing.id) {
        await api.updateInstance(editing.id, editing);
      } else {
        await api.createInstance(editing);
      }
      setEditing(null);
      await reload();
    } catch (e) {
      setError(e instanceof ApiError ? e.message : "error guardando");
    }
  }

  async function handleDelete(id: string) {
    if (!confirm("Eliminar esta instancia?")) return;
    await api.deleteInstance(id);
    await reload();
  }

  return (
    <div>
      <div className="mb-6 flex items-center justify-between">
        <h1 className="text-2xl font-semibold text-white">Instancias</h1>
        <button
          onClick={() => setEditing(EMPTY)}
          className="flex items-center gap-2 rounded-lg bg-gradient-to-r from-eclipse-orange to-eclipse-rose px-4 py-2 text-sm font-semibold text-black"
        >
          <Plus size={16} /> Nueva instancia
        </button>
      </div>

      <div className="overflow-hidden rounded-2xl border border-eclipse-border">
        <table className="w-full text-sm">
          <thead className="bg-eclipse-surface-2 text-left text-xs uppercase tracking-wide text-zinc-500">
            <tr>
              <th className="px-4 py-3">Nombre</th>
              <th className="px-4 py-3">MC</th>
              <th className="px-4 py-3">Loader</th>
              <th className="px-4 py-3">Pack</th>
              <th className="px-4 py-3">Disponibilidad</th>
              <th className="px-4 py-3">Manifiesto</th>
              <th className="px-4 py-3"></th>
            </tr>
          </thead>
          <tbody>
            {instances.map((i) => (
              <tr key={i.id} className="border-t border-eclipse-border/60">
                <td className="px-4 py-3 font-medium text-white">{i.name}</td>
                <td className="px-4 py-3 text-zinc-400">{i.minecraft_version}</td>
                <td className="px-4 py-3 text-zinc-400">
                  {i.loader.kind} {i.loader.version}
                </td>
                <td className="px-4 py-3 text-zinc-400">{i.modpack_version}</td>
                <td className="px-4 py-3">
                  <span
                    className={
                      i.availability === "active"
                        ? "text-emerald-400"
                        : i.availability === "maintenance"
                          ? "text-amber-400"
                          : "text-red-400"
                    }
                  >
                    {i.availability}
                  </span>
                </td>
                <td className="px-4 py-3 text-zinc-400">
                  <span className="flex items-center gap-1">
                    <FileCode2 size={13} /> {i.has_manifest ? "publicado" : "sin publicar"}
                  </span>
                </td>
                <td className="px-4 py-3">
                  <div className="flex justify-end gap-2">
                    <button onClick={() => setEditing(i)} className="text-zinc-400 hover:text-white">
                      <Pencil size={15} />
                    </button>
                    <button onClick={() => handleDelete(i.id)} className="text-zinc-400 hover:text-red-400">
                      <Trash2 size={15} />
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {editing && (
        <div className="fixed inset-0 flex items-center justify-center bg-black/60 p-4">
          <div className="w-full max-w-lg rounded-2xl border border-eclipse-border bg-eclipse-surface p-6">
            <h2 className="mb-4 text-lg font-semibold text-white">
              {editing.id ? "Editar instancia" : "Nueva instancia"}
            </h2>

            <div className="grid grid-cols-2 gap-3">
              <Field label="Slug">
                <input
                  value={editing.slug ?? ""}
                  onChange={(e) => setEditing({ ...editing, slug: e.target.value })}
                  className="input"
                />
              </Field>
              <Field label="Nombre">
                <input
                  value={editing.name ?? ""}
                  onChange={(e) => setEditing({ ...editing, name: e.target.value })}
                  className="input"
                />
              </Field>
              <Field label="Version Minecraft">
                <input
                  value={editing.minecraft_version ?? ""}
                  onChange={(e) => setEditing({ ...editing, minecraft_version: e.target.value })}
                  className="input"
                />
              </Field>
              <Field label="Loader">
                <select
                  value={editing.loader?.kind ?? "fabric"}
                  onChange={(e) =>
                    setEditing({ ...editing, loader: { kind: e.target.value, version: editing.loader?.version ?? "" } })
                  }
                  className="input"
                >
                  <option value="fabric">Fabric</option>
                  <option value="forge">Forge</option>
                  <option value="neoforge">NeoForge</option>
                  <option value="quilt">Quilt</option>
                  <option value="vanilla">Vanilla</option>
                </select>
              </Field>
              <Field label="Version del loader">
                <input
                  value={editing.loader?.version ?? ""}
                  onChange={(e) =>
                    setEditing({ ...editing, loader: { kind: editing.loader?.kind ?? "fabric", version: e.target.value } })
                  }
                  className="input"
                />
              </Field>
              <Field label="Version del modpack">
                <input
                  value={editing.modpack_version ?? ""}
                  onChange={(e) => setEditing({ ...editing, modpack_version: e.target.value })}
                  className="input"
                />
              </Field>
              <Field label="Java">
                <input
                  type="number"
                  value={editing.java_version ?? 17}
                  onChange={(e) => setEditing({ ...editing, java_version: Number(e.target.value) })}
                  className="input"
                />
              </Field>
              <Field label="RAM recomendada (MB)">
                <input
                  type="number"
                  value={editing.recommended_memory_mb ?? 4096}
                  onChange={(e) => setEditing({ ...editing, recommended_memory_mb: Number(e.target.value) })}
                  className="input"
                />
              </Field>
              <Field label="Disponibilidad">
                <select
                  value={editing.availability ?? "active"}
                  onChange={(e) =>
                    setEditing({ ...editing, availability: e.target.value as InstanceDto["availability"] })
                  }
                  className="input"
                >
                  <option value="active">Activa</option>
                  <option value="maintenance">Mantenimiento</option>
                  <option value="suspended">Suspendida</option>
                </select>
              </Field>
            </div>

            <Field label="Tagline" className="mt-3">
              <input
                value={editing.tagline ?? ""}
                onChange={(e) => setEditing({ ...editing, tagline: e.target.value })}
                className="input"
              />
            </Field>

            <Field label="Descripcion" className="mt-3">
              <textarea
                value={editing.description ?? ""}
                onChange={(e) => setEditing({ ...editing, description: e.target.value })}
                className="input h-20"
              />
            </Field>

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

function Field({
  label,
  children,
  className,
}: {
  label: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <label className={`block text-xs text-zinc-400 ${className ?? ""}`}>
      {label}
      <div className="mt-1">{children}</div>
    </label>
  );
}
