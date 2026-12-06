import { useEffect, useState } from "react";
import { ShieldAlert, CheckCircle2 } from "lucide-react";
import { api, type EacAlertDto } from "../lib/api";

const KIND_LABEL: Record<string, string> = {
  unknown_file: "Archivo desconocido",
  modified_file: "Archivo modificado",
  missing_file: "Archivo faltante",
  forbidden_resource_pack: "Resource pack no permitido",
  check_error: "Error de comprobacion",
  possible_manipulation: "Posible manipulacion",
};

const RESULT_TONE: Record<string, string> = {
  informative: "text-zinc-400",
  suspicious: "text-amber-400",
  blocked: "text-red-400",
  reviewed: "text-emerald-400",
};

export function Eac() {
  const [alerts, setAlerts] = useState<EacAlertDto[]>([]);

  async function reload() {
    setAlerts(await api.listEacAlerts());
  }

  useEffect(() => {
    reload().catch(() => {});
  }, []);

  async function markReviewed(id: string) {
    await api.reviewEacAlert(id, { result: "reviewed" });
    await reload();
  }

  return (
    <div>
      <h1 className="mb-6 text-2xl font-semibold text-white">EAC — Eclipse Anti-cheat</h1>

      <div className="overflow-hidden rounded-2xl border border-eclipse-border">
        <table className="w-full text-sm">
          <thead className="bg-eclipse-surface-2 text-left text-xs uppercase tracking-wide text-zinc-500">
            <tr>
              <th className="px-4 py-3">Tipo</th>
              <th className="px-4 py-3">Detalle</th>
              <th className="px-4 py-3">Instancia</th>
              <th className="px-4 py-3">Resultado</th>
              <th className="px-4 py-3">Fecha</th>
              <th className="px-4 py-3"></th>
            </tr>
          </thead>
          <tbody>
            {alerts.map((a) => (
              <tr key={a.id} className="border-t border-eclipse-border/60">
                <td className="px-4 py-3 text-zinc-300">
                  <span className="flex items-center gap-2">
                    <ShieldAlert size={14} className="text-eclipse-rose" />
                    {KIND_LABEL[a.kind] ?? a.kind}
                  </span>
                </td>
                <td className="max-w-xs truncate px-4 py-3 text-zinc-400">{a.detail || a.file_path}</td>
                <td className="px-4 py-3 text-zinc-500">{a.instance_id}</td>
                <td className={`px-4 py-3 ${RESULT_TONE[a.result] ?? "text-zinc-400"}`}>{a.result}</td>
                <td className="px-4 py-3 text-zinc-500">{new Date(a.created_at).toLocaleString()}</td>
                <td className="px-4 py-3">
                  {!a.reviewed && (
                    <button
                      onClick={() => markReviewed(a.id)}
                      className="flex items-center gap-1 text-xs text-zinc-400 hover:text-emerald-400"
                    >
                      <CheckCircle2 size={14} /> Marcar revisada
                    </button>
                  )}
                </td>
              </tr>
            ))}
            {alerts.length === 0 && (
              <tr>
                <td colSpan={6} className="px-4 py-8 text-center text-zinc-600">
                  Sin alertas registradas todavia.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
