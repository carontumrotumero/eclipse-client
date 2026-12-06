import { NavLink, Outlet } from "react-router-dom";
import { LayoutDashboard, Boxes, Newspaper, ShieldAlert, LogOut } from "lucide-react";
import { useAuthStore } from "../lib/store";
import { cn } from "../lib/utils";

const NAV = [
  { to: "/", label: "Resumen", icon: LayoutDashboard, end: true },
  { to: "/instances", label: "Instancias", icon: Boxes },
  { to: "/news", label: "Noticias", icon: Newspaper },
  { to: "/eac", label: "EAC - Eclipse Anti-cheat", icon: ShieldAlert },
];

export function Layout() {
  const logout = useAuthStore((s) => s.logout);

  return (
    <div className="flex h-screen">
      <aside className="flex w-64 shrink-0 flex-col border-r border-eclipse-border bg-eclipse-surface/60 p-4">
        <div className="mb-6 flex items-center gap-2 px-2">
          <div className="h-8 w-8 rounded-full bg-gradient-to-br from-eclipse-orange to-eclipse-magenta" />
          <span className="font-semibold tracking-wide text-white">Eclipse Panel</span>
        </div>

        <nav className="flex flex-1 flex-col gap-1">
          {NAV.map(({ to, label, icon: Icon, end }) => (
            <NavLink
              key={to}
              to={to}
              end={end}
              className={({ isActive }) =>
                cn(
                  "flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors",
                  isActive
                    ? "bg-white/10 text-white"
                    : "text-zinc-400 hover:bg-white/5 hover:text-zinc-200",
                )
              }
            >
              <Icon size={16} />
              {label}
            </NavLink>
          ))}
        </nav>

        <button
          onClick={logout}
          className="flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-zinc-500 hover:bg-white/5 hover:text-red-400"
        >
          <LogOut size={16} /> Cerrar sesion
        </button>
      </aside>

      <main className="flex-1 overflow-y-auto p-8">
        <Outlet />
      </main>
    </div>
  );
}
