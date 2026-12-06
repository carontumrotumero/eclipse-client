import { useState } from "react";
import { Upload, User } from "lucide-react";
import { Button } from "../ui/Button";
import { Card } from "../ui/Card";
import { Badge } from "../ui/Badge";
import { mockAccount } from "../../lib/mockData";

export function SkinsView() {
  const [selected, setSelected] = useState(0);
  const savedSkins = ["Classic Steve", "Night Rider", "Eclipse Hood"];

  return (
    <div className="h-full overflow-y-auto px-8 py-8">
      <div className="mb-6 flex items-center justify-between">
        <h1 className="font-display text-4xl font-semibold tracking-wide text-white">Skins</h1>
        <Badge tone={mockAccount.kind === "premium" ? "success" : "info"}>
          {mockAccount.kind === "premium" ? "Cuenta Premium" : "Cuenta Eclipse"}
        </Badge>
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-[320px_1fr]">
        <Card className="flex flex-col items-center gap-4 p-6">
          <div className="flex h-56 w-40 items-center justify-center rounded-xl bg-gradient-to-b from-eclipse-surface-2 to-eclipse-void">
            <User size={72} className="text-zinc-600" />
          </div>
          <p className="font-display text-xl tracking-wide text-white">{mockAccount.username}</p>
          <Button variant="primary" className="w-full">
            <Upload size={16} /> Subir skin PNG
          </Button>
          <p className="text-center text-[11px] text-zinc-500">
            PNG 64x64 o 64x32. Max 1 MB.
          </p>
        </Card>

        <Card className="p-6">
          <h2 className="mb-4 font-display text-xl tracking-wide text-white">Skins guardadas</h2>
          <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
            {savedSkins.map((name, i) => (
              <button
                key={name}
                onClick={() => setSelected(i)}
                className={`flex flex-col items-center gap-2 rounded-xl border p-4 transition-all ${
                  selected === i
                    ? "border-eclipse-rose/60 bg-white/5"
                    : "border-eclipse-border hover:border-eclipse-rose/30"
                }`}
              >
                <div className="flex h-20 w-14 items-center justify-center rounded-lg bg-eclipse-surface-2">
                  <User size={28} className="text-zinc-600" />
                </div>
                <span className="text-xs text-zinc-300">{name}</span>
              </button>
            ))}
          </div>
        </Card>
      </div>
    </div>
  );
}
