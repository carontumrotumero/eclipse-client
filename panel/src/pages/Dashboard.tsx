import { useEffect, useState } from "react";
import { Boxes, Newspaper, ShieldAlert, Users } from "lucide-react";
import { api } from "../lib/api";

export function Dashboard() {
  const [summary, setSummary] = useState<Record<string, number> | null>(null);

  useEffect(() => {
    api.summary().then(setSummary).catch(() => setSummary(null));
  }, []);

  const cards = [
    { key: "instances", label: "Instancias", icon: Boxes },
    { key: "accounts", label: "Cuentas registradas", icon: Users },
    { key: "news", label: "Noticias publicadas", icon: Newspaper },
    { key: "pending_eac_alerts", label: "Alertas EAC pendientes", icon: ShieldAlert },
  ];

  return (
    <div>
      <h1 className="mb-6 text-2xl font-semibold text-white">Resumen</h1>
      <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
        {cards.map(({ key, label, icon: Icon }) => (
          <div key={key} className="rounded-2xl border border-eclipse-border bg-eclipse-surface p-5">
            <Icon size={18} className="mb-3 text-eclipse-rose" />
            <p className="text-3xl font-semibold text-white">{summary?.[key] ?? "–"}</p>
            <p className="mt-1 text-xs text-zinc-500">{label}</p>
          </div>
        ))}
      </div>
    </div>
  );
}
