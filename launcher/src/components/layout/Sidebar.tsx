import { Home, Shirt, LayoutGrid, Settings, Plus } from "lucide-react";
import { useAppStore, type NavSection } from "../../lib/store";
import { cn } from "../../lib/utils";

const NAV_ITEMS: { id: NavSection; icon: typeof Home; label: string }[] = [
  { id: "home", icon: Home, label: "Inicio" },
  { id: "skins", icon: Shirt, label: "Skins" },
  { id: "instances", icon: LayoutGrid, label: "Instancias" },
];

export function Sidebar() {
  const nav = useAppStore((s) => s.nav);
  const setNav = useAppStore((s) => s.setNav);
  const instances = useAppStore((s) => s.instances);
  const selectedId = useAppStore((s) => s.selectedInstanceId);
  const selectInstance = useAppStore((s) => s.selectInstance);

  return (
    <aside className="flex h-full w-[76px] flex-col items-center gap-2 border-r border-eclipse-border/60 bg-eclipse-abyss/80 py-4">
      <div className="mb-3 flex h-10 w-10 items-center justify-center">
        <div className="h-9 w-9 rounded-full bg-gradient-to-br from-eclipse-amber via-eclipse-orange to-eclipse-magenta p-[2px]">
          <div className="flex h-full w-full items-center justify-center rounded-full bg-eclipse-void">
            <span className="font-display text-lg font-semibold eclipse-gradient-text">E</span>
          </div>
        </div>
      </div>

      <nav className="flex flex-col items-center gap-1.5">
        {NAV_ITEMS.map(({ id, icon: Icon, label }) => {
          const active = nav === id;
          return (
            <button
              key={id}
              onClick={() => setNav(id)}
              title={label}
              className={cn(
                "group relative flex h-11 w-11 items-center justify-center rounded-xl transition-all",
                active
                  ? "bg-gradient-to-br from-eclipse-orange/20 to-eclipse-magenta/20 text-white"
                  : "text-zinc-500 hover:bg-white/5 hover:text-zinc-200",
              )}
            >
              {active && (
                <span className="absolute left-0 h-5 w-[3px] -translate-x-[9px] rounded-full bg-gradient-to-b from-eclipse-orange to-eclipse-magenta" />
              )}
              <Icon size={20} strokeWidth={2} />
            </button>
          );
        })}
      </nav>

      <div className="my-2 h-px w-8 bg-eclipse-border/60" />

      <div className="flex flex-1 flex-col items-center gap-2 overflow-y-auto">
        {instances.map((inst) => (
          <button
            key={inst.id}
            onClick={() => {
              selectInstance(inst.id);
              setNav("home");
            }}
            title={inst.name}
            className={cn(
              "relative flex h-10 w-10 shrink-0 items-center justify-center rounded-xl text-[11px] font-bold uppercase transition-all",
              "bg-eclipse-surface-2 border border-eclipse-border",
              selectedId === inst.id
                ? "ring-2 ring-eclipse-rose/70 text-white"
                : "text-zinc-400 hover:text-white hover:border-eclipse-rose/40",
            )}
          >
            {inst.name.slice(0, 2)}
          </button>
        ))}
        <button
          title="Agregar instancia"
          className="flex h-10 w-10 items-center justify-center rounded-xl border border-dashed border-eclipse-border text-zinc-600 hover:text-eclipse-rose hover:border-eclipse-rose/50"
        >
          <Plus size={16} />
        </button>
      </div>

      <button
        onClick={() => setNav("settings")}
        title="Configuracion"
        className={cn(
          "flex h-11 w-11 items-center justify-center rounded-xl transition-all",
          nav === "settings" ? "text-white bg-white/5" : "text-zinc-500 hover:text-zinc-200 hover:bg-white/5",
        )}
      >
        <Settings size={20} />
      </button>
    </aside>
  );
}
