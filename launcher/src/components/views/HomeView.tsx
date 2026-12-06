import { motion } from "framer-motion";
import { Flame, Bell, Pin } from "lucide-react";
import { useAppStore } from "../../lib/store";
import { mockNews } from "../../lib/mockData";
import { InstanceBar } from "../layout/InstanceBar";
import { Badge } from "../ui/Badge";

export function HomeView() {
  const instance = useAppStore((s) => s.selectedInstance());
  const featured = mockNews.find((n) => n.featured) ?? mockNews[0];
  const rest = mockNews.filter((n) => n.id !== featured.id);

  return (
    <div className="relative flex h-full flex-col">
      <div className="relative flex-1 overflow-hidden">
        <div
          className="absolute inset-0 bg-gradient-to-br from-eclipse-purple/40 via-eclipse-void to-eclipse-void"
          style={{
            backgroundImage:
              "radial-gradient(circle at 70% 20%, rgba(229,37,160,0.25), transparent 55%), radial-gradient(circle at 20% 80%, rgba(255,138,61,0.2), transparent 55%)",
          }}
        />
        <div className="eclipse-noise absolute inset-0" />

        <div className="relative z-10 flex h-full flex-col px-8 pt-8">
          <header className="mb-6 flex items-center justify-between">
            <div>
              <p className="text-xs uppercase tracking-[0.3em] text-eclipse-rose/80">
                Eclipse Studio
              </p>
              <h1 className="font-display text-4xl font-semibold tracking-wide text-white">
                Centro de novedades
              </h1>
            </div>
            <button className="eclipse-glass flex h-10 w-10 items-center justify-center rounded-full text-zinc-300 hover:text-white">
              <Bell size={18} />
            </button>
          </header>

          <motion.div
            initial={{ opacity: 0, y: 12 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.4 }}
            className="eclipse-glass eclipse-gradient-border relative mb-5 flex min-h-[220px] flex-col justify-end overflow-hidden rounded-3xl p-7"
          >
            <div
              className="absolute inset-0 opacity-70"
              style={{
                backgroundImage:
                  "linear-gradient(120deg, rgba(255,138,61,0.25), rgba(229,37,160,0.25) 50%, rgba(124,58,237,0.25))",
              }}
            />
            <div className="relative z-10 flex items-center gap-2">
              <Badge tone="info" className="flex items-center gap-1">
                <Flame size={11} /> Destacado
              </Badge>
              {featured.instanceId && <Badge>Instancia</Badge>}
            </div>
            <h2 className="relative z-10 mt-3 max-w-2xl font-display text-3xl font-semibold tracking-wide text-white">
              {featured.title}
            </h2>
            <p className="relative z-10 mt-2 max-w-2xl text-sm text-zinc-200/90">
              {featured.excerpt}
            </p>
          </motion.div>

          <div className="grid flex-1 grid-cols-1 gap-4 overflow-y-auto pb-4 sm:grid-cols-2 xl:grid-cols-3">
            {rest.map((item, i) => (
              <motion.article
                key={item.id}
                initial={{ opacity: 0, y: 14 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.35, delay: 0.05 * i }}
                className="eclipse-glass flex flex-col gap-2 rounded-2xl p-4 hover:border-eclipse-rose/40"
              >
                <div className="flex items-center justify-between">
                  <Pin size={12} className="text-zinc-500" />
                  <span className="text-[11px] text-zinc-500">
                    {new Date(item.publishedAt).toLocaleDateString("es", {
                      day: "2-digit",
                      month: "short",
                    })}
                  </span>
                </div>
                <h3 className="font-display text-lg font-medium tracking-wide text-white">
                  {item.title}
                </h3>
                <p className="line-clamp-2 text-xs text-zinc-400">{item.excerpt}</p>
              </motion.article>
            ))}
          </div>
        </div>
      </div>

      <InstanceBar instance={instance} />
    </div>
  );
}
