import { useEffect } from "react";
import { useAppStore } from "./lib/store";
import { onInstallProgress } from "./lib/tauri";
import { Sidebar } from "./components/layout/Sidebar";
import { HomeView } from "./components/views/HomeView";
import { InstancesView } from "./components/views/InstancesView";
import { SkinsView } from "./components/views/SkinsView";
import { SettingsView } from "./components/views/SettingsView";

function App() {
  const nav = useAppStore((s) => s.nav);
  const loadInstances = useAppStore((s) => s.loadInstances);
  const setTaskProgress = useAppStore((s) => s.setTaskProgress);

  useEffect(() => {
    loadInstances();
    const unlisten = onInstallProgress((task) => setTaskProgress(task.instanceId, task));
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [loadInstances, setTaskProgress]);

  return (
    <div className="flex h-screen w-screen bg-eclipse-void">
      <Sidebar />
      <main className="min-w-0 flex-1">
        {nav === "home" && <HomeView />}
        {nav === "instances" && <InstancesView />}
        {nav === "skins" && <SkinsView />}
        {nav === "settings" && <SettingsView />}
      </main>
    </div>
  );
}

export default App;
