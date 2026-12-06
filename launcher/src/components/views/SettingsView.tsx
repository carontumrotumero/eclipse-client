import type { ReactNode } from "react";
import { useEffect, useState } from "react";
import { FolderOpen, Trash2, Info, Server, Check } from "lucide-react";
import { useAppStore } from "../../lib/store";
import { tauriApi } from "../../lib/tauri";
import { Card } from "../ui/Card";
import { Button } from "../ui/Button";

function Toggle({ checked, onChange }: { checked: boolean; onChange: () => void }) {
  return (
    <button
      onClick={onChange}
      className={`relative h-6 w-11 rounded-full transition-colors ${
        checked ? "bg-gradient-to-r from-eclipse-orange to-eclipse-rose" : "bg-eclipse-surface-2"
      }`}
    >
      <span
        className={`absolute top-1 h-4 w-4 rounded-full bg-white transition-transform ${
          checked ? "translate-x-6" : "translate-x-1"
        }`}
      />
    </button>
  );
}

export function SettingsView() {
  const musicMuted = useAppStore((s) => s.musicMuted);
  const toggleMusic = useAppStore((s) => s.toggleMusic);
  const videosEnabled = useAppStore((s) => s.videosEnabled);
  const toggleVideos = useAppStore((s) => s.toggleVideos);
  const volume = useAppStore((s) => s.volume);
  const setVolume = useAppStore((s) => s.setVolume);
  const loadInstances = useAppStore((s) => s.loadInstances);

  const [backendUrl, setBackendUrl] = useState("");
  const [saved, setSaved] = useState(false);
  const [clearing, setClearing] = useState(false);

  useEffect(() => {
    tauriApi.getSettings().then((s) => setBackendUrl(s.backend_url));
  }, []);

  async function saveBackendUrl() {
    const current = await tauriApi.getSettings();
    await tauriApi.updateSettings({ ...current, backend_url: backendUrl });
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
    await loadInstances();
  }

  async function handleClearCache() {
    setClearing(true);
    try {
      await tauriApi.clearCache();
    } finally {
      setClearing(false);
    }
  }

  return (
    <div className="h-full overflow-y-auto px-8 py-8">
      <h1 className="mb-6 font-display text-4xl font-semibold tracking-wide text-white">
        Configuracion
      </h1>

      <div className="grid max-w-3xl gap-5">
        <Card className="p-6">
          <h2 className="mb-4 flex items-center gap-2 font-display text-lg tracking-wide text-white">
            <Server size={16} /> Servidor
          </h2>
          <Row label="URL del backend de Eclipse Studio">
            <div className="flex items-center gap-2">
              <input
                value={backendUrl}
                onChange={(e) => setBackendUrl(e.target.value)}
                placeholder="http://localhost:8787"
                className="w-64 rounded-lg border border-eclipse-border bg-eclipse-surface-2 px-3 py-1.5 text-sm text-zinc-100 outline-none focus:border-eclipse-rose/60"
              />
              <Button size="sm" variant="secondary" onClick={saveBackendUrl}>
                {saved ? <Check size={14} /> : "Guardar"}
              </Button>
            </div>
          </Row>
        </Card>

        <Card className="p-6">
          <h2 className="mb-4 font-display text-lg tracking-wide text-white">Rendimiento</h2>
          <div className="space-y-4">
            <Row label="Memoria asignada (RAM)">
              <input
                type="range"
                min={2048}
                max={16384}
                step={512}
                defaultValue={4096}
                className="w-48 accent-eclipse-rose"
              />
            </Row>
            <Row label="Deteccion automatica de Java">
              <Toggle checked onChange={() => {}} />
            </Row>
            <Row label="Animaciones de interfaz">
              <Toggle checked onChange={() => {}} />
            </Row>
          </div>
        </Card>

        <Card className="p-6">
          <h2 className="mb-4 font-display text-lg tracking-wide text-white">Multimedia</h2>
          <div className="space-y-4">
            <Row label="Musica ambiental">
              <Toggle checked={!musicMuted} onChange={toggleMusic} />
            </Row>
            <Row label="Volumen">
              <input
                type="range"
                min={0}
                max={1}
                step={0.01}
                value={volume}
                onChange={(e) => setVolume(parseFloat(e.target.value))}
                className="w-48 accent-eclipse-rose"
              />
            </Row>
            <Row label="Videos de fondo">
              <Toggle checked={videosEnabled} onChange={toggleVideos} />
            </Row>
          </div>
        </Card>

        <Card className="p-6">
          <h2 className="mb-4 font-display text-lg tracking-wide text-white">Mantenimiento</h2>
          <div className="flex flex-wrap gap-3">
            <Button variant="secondary" onClick={() => tauriApi.openLogsDir()}>
              <FolderOpen size={16} /> Carpeta de logs
            </Button>
            <Button variant="secondary" onClick={handleClearCache} disabled={clearing}>
              <Trash2 size={16} /> {clearing ? "Limpiando..." : "Limpiar cache"}
            </Button>
          </div>
        </Card>

        <div className="flex items-center gap-2 text-xs text-zinc-500">
          <Info size={14} /> Eclipse Client v0.1.0 &middot; Eclipse Studio
        </div>
      </div>
    </div>
  );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-sm text-zinc-300">{label}</span>
      {children}
    </div>
  );
}
