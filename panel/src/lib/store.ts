import { create } from "zustand";
import { setToken } from "./api";

interface AuthState {
  token: string | null;
  login: (token: string) => void;
  logout: () => void;
}

export const useAuthStore = create<AuthState>((set) => ({
  token: localStorage.getItem("eclipse_admin_token"),
  login: (token) => {
    setToken(token);
    set({ token });
  },
  logout: () => {
    setToken(null);
    set({ token: null });
  },
}));
