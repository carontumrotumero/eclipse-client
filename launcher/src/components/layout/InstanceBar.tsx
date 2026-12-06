import { motion, AnimatePresence } from "framer-motion";
import { Play, Download, Wrench, RefreshCcw, HardDrive, Boxes } from "lucide-react";
import { useAppStore } from "../../lib/store";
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
  const disabled = instance.status === "suspended" || instance.status === "maintenance";

  return (
    <Button
      size="lg"
      variant={disabled ? "secondary" : "primary"}
      disabled={disabled}
      className="font-display shrink-0 tracking-widest"
    >
      <Icon size={18} />
      {label}
    </Button>
  );
}
