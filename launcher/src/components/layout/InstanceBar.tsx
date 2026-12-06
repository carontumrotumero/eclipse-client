import { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { Play, Download, Wrench, RefreshCcw, HardDrive, Boxes, Loader2 } from "lucide-react";
import { useAppStore } from "../../lib/store";
import { tauriApi } from "../../lib/tauri";
import { Button } from "../ui/Button";
import { Progress } from "../ui/Progress";
import { Badge } from "../ui/Badge";
import { formatBytes } from "../../lib/utils";
import type { Instance } from "../../lib/types";

function statusBadge(status: Instance["status"]) {
  switch (status) {
    case "up_to_date":
      return <Badge tone="success">Actualizado</Badge>;
    case "update_available":
      return <Badge tone="warning">Actualizacion pendiente</Badge>;
    case "downloading":
      return <Badge tone="info">Descargando</Badge>;
    case "installing":
      return <Badge tone="info">Instalando</Badge>;
    case "repairing":
      return <Badge tone="warning">Reparando</Badge>;
    case "error":
      return <Badge tone="danger">Error</Badge>;
    case "suspended":
      return <Badge tone="danger">Suspendida</Badge>;
    case "maintenance":
      return <Badge tone="warning">Mantenimiento</Badge>;
    default:
      return <Badge>No instalada</Badge>;
  }
}

function actionFor(status: Instance["status"]) {
  switch (status) {
    case "not_installed":
      return { label: "INSTALAR", icon: Download };
    case "update_available":
      return { label: "ACTUALIZAR", icon: RefreshCcw };
    case "error":
      return { label: "REPARAR", icon: Wrench };
    case "suspended":
    case "maintenance":
      return { label: "NO DISPONIBLE", icon: Wrench };
    default:
      return { label: "JUGAR", icon: Play };
  }
}

export function InstanceBar({ instance }: { instance: Instance | undefined }) {
  const task = useAppStore((s) => (instance ? s.tasks[instance.id] : undefined));

  return (
    <AnimatePresence mode="wait">
      {instance && (
        <motion.div
          key={instance.id}
          initial={{ opacity: 0, y: 24 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 24 }}
          transition={{ duration: 0.25, ease: "easeOut" }}
          className="eclipse-glass eclipse-gradient-border relative mx-5 mb-5 flex items-center gap-5 rounded-2xl px-5 py-4 shadow-2xl"
        >
          <div className="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-eclipse-amber via-eclipse-orange to-eclipse-rose font-display text-2xl font-bold text-black shadow-glow-orange">
            {instance.name.slice(0, 1)}
          </div>

          <div className="flex min-w-0 flex-1 flex-col gap-1.5">
            <div className="flex items-center gap-2">
              <h3 className="truncate font-display text-xl font-semibold tracking-wide text-white">
                {instance.name}
              </h3>
              {statusBadge(instance.status)}
            </div>

            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-zinc-400">
              <span>MC {instance.minecraftVersion}</span>
              <span className="capitalize">
                {instance.loader.kind} {instance.loader.version}
              </span>
              <span>Pack v{instance.modpackVersion}</span>
              {instance.modCount && (
                <span className="flex items-center gap-1">
                  <Boxes size={12} /> {instance.modCount} mods
                </span>
              )}
              <span className="flex items-center gap-1">
                <HardDrive size={12} /> {formatBytes(instance.downloadSizeBytes)}
              </span>
            </div>

            {task && task.phase !== "done" && (
              <div className="mt-1 flex items-center gap-3">
                <Progress value={task.progress} className="max-w-xs" />
                <span className="whitespace-nowrap text-[11px] text-zinc-400">
                  {task.message ?? `${Math.round(task.progress)}%`}
                </span>
              </div>
            )}
          </div>

          <ActionButton instance={instance} />
        </motion.div>
      )}
    </AnimatePresence>
  );
}

function ActionButton({ instance }: { instance: Instance }) {
  const { label, icon: Icon } = actionFor(instance.status);
  const unavailable = instance.status === "suspended" || instance.status === "maintenance";
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const loadInstances = useAppStore((s) => s.loadInstances);

  async function runInstall() {
    setBusy(true);
    setError(null);
    try {
      await tauriApi.startInstall(instance.id);
      await tauriApi.prepareLaunch(instance.id);
      await loadInstances();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function runRepair() {
    setBusy(true);
    setError(null);
    try {
      await tauriApi.startRepair(instance.id);
      await tauriApi.prepareLaunch(instance.id);
      await loadInstances();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function runPlay() {
    setBusy(true);
    setError(null);
    try {
      const javaInstalls = await tauriApi.detectJava();
      const java = javaInstalls[0];
      if (!java) {
        throw new Error("No se encontro una instalacion de Java. Configurala en Configuracion.");
      }
      await tauriApi.launchInstance(instance.id, java.path);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  function handleClick() {
    if (unavailable || busy) return;
    if (instance.status === "not_installed" || instance.status === "update_available") {
      runInstall();
    } else if (instance.status === "error") {
      runRepair();
    } else {
      runPlay();
    }
  }

  return (
    <div className="flex flex-col items-end gap-1">
      <Button
        size="lg"
        variant={unavailable ? "secondary" : "primary"}
        disabled={unavailable || busy}
        onClick={handleClick}
        className="font-display shrink-0 tracking-widest"
      >
        {busy ? <Loader2 size={18} className="animate-spin" /> : <Icon size={18} />}
        {busy ? "..." : label}
      </Button>
      {error && <span className="max-w-[220px] truncate text-[11px] text-red-400">{error}</span>}
    </div>
  );
}
