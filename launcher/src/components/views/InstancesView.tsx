import { motion } from "framer-motion";
import { HardDrive, Boxes } from "lucide-react";
import { useAppStore } from "../../lib/store";
import { Badge } from "../ui/Badge";
import { formatBytes, cn } from "../../lib/utils";

export function InstancesView() {
  const instances = useAppStore((s) => s.instances);
  const selectedId = useAppStore((s) => s.selectedInstanceId);
  const selectInstance = useAppStore((s) => s.selectInstance);
  const setNav = useAppStore((s) => s.setNav);

  return (
    <div className="h-full overflow-y-auto px-8 py-8">
      <h1 className="mb-6 font-display text-4xl font-semibold tracking-wide text-white">
        Instancias
      </h1>

      <div className="grid grid-cols-1 gap-5 sm:grid-cols-2 xl:grid-cols-3">
        {instances.map((inst, i) => (
          <motion.button
            key={inst.id}
            initial={{ opacity: 0, y: 14 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.3, delay: 0.04 * i }}
            onClick={() => {
              selectInstance(inst.id);
              setNav("home");
            }}
            className={cn(
              "eclipse-glass group relative flex flex-col overflow-hidden rounded-2xl p-5 text-left transition-all hover:-translate-y-1 hover:shadow-2xl",
              selectedId === inst.id && "ring-2 ring-eclipse-rose/60",
            )}
          >
            <div
              className="absolute inset-0 opacity-0 transition-opacity group-hover:opacity-100"
              style={{
                backgroundImage:
                  "linear-gradient(135deg, rgba(255,138,61,0.12), rgba(229,37,160,0.12))",
              }}
            />
            <div className="relative z-10 mb-4 flex items-start justify-between">
              <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-gradient-to-br from-eclipse-amber via-eclipse-orange to-eclipse-rose font-display text-xl font-bold text-black">
                {inst.name.slice(0, 1)}
              </div>
              {inst.availability !== "active" ? (
                <Badge tone="danger">
                  {inst.availability === "suspended" ? "Suspendida" : "Mantenimiento"}
                </Badge>
              ) : inst.status === "update_available" ? (
                <Badge tone="warning">Actualizacion</Badge>
              ) : (
                <Badge tone="success">Al dia</Badge>
              )}
            </div>

            <h3 className="relative z-10 font-display text-2xl font-semibold tracking-wide text-white">
              {inst.name}
            </h3>
            <p className="relative z-10 mt-1 line-clamp-2 text-xs text-zinc-400">
              {inst.tagline}
            </p>

            <div className="relative z-10 mt-4 flex items-center gap-4 text-[11px] text-zinc-500">
              <span>MC {inst.minecraftVersion}</span>
              <span className="capitalize">{inst.loader.kind}</span>
              {inst.modCount && (
                <span className="flex items-center gap-1">
                  <Boxes size={11} /> {inst.modCount}
                </span>
              )}
              <span className="flex items-center gap-1">
                <HardDrive size={11} /> {formatBytes(inst.downloadSizeBytes)}
              </span>
            </div>
          </motion.button>
        ))}
      </div>
    </div>
  );
}
