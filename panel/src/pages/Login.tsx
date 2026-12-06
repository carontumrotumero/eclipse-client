import type { FormEvent } from "react";
import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { api, ApiError } from "../lib/api";
import { useAuthStore } from "../lib/store";

export function Login() {
  const [username, setUsername] = useState("admin");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const login = useAuthStore((s) => s.login);
  const navigate = useNavigate();

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const { token } = await api.adminLogin(username, password);
      login(token);
      navigate("/");
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "error de conexion");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="flex h-screen items-center justify-center">
      <form
        onSubmit={handleSubmit}
        className="w-full max-w-sm rounded-2xl border border-eclipse-border bg-eclipse-surface p-8"
      >
        <div className="mb-6 flex items-center gap-2">
          <div className="h-9 w-9 rounded-full bg-gradient-to-br from-eclipse-orange to-eclipse-magenta" />
          <h1 className="text-xl font-semibold text-white">Eclipse Panel</h1>
        </div>

        <label className="mb-1 block text-xs text-zinc-400">Usuario</label>
        <input
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          className="mb-4 w-full rounded-lg border border-eclipse-border bg-eclipse-surface-2 px-3 py-2 text-sm outline-none focus:border-eclipse-rose/60"
        />

        <label className="mb-1 block text-xs text-zinc-400">Contrasena</label>
        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          className="mb-4 w-full rounded-lg border border-eclipse-border bg-eclipse-surface-2 px-3 py-2 text-sm outline-none focus:border-eclipse-rose/60"
        />

        {error && <p className="mb-4 text-xs text-red-400">{error}</p>}

        <button
          type="submit"
          disabled={loading}
          className="w-full rounded-lg bg-gradient-to-r from-eclipse-orange to-eclipse-rose py-2 text-sm font-semibold text-black disabled:opacity-50"
        >
          {loading ? "Ingresando..." : "Ingresar"}
        </button>
      </form>
    </div>
  );
}
