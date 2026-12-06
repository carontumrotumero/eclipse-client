import { cn } from "../../lib/utils";

export function Progress({ value, className }: { value: number; className?: string }) {
  const clamped = Math.min(100, Math.max(0, value));
  return (
    <div className={cn("h-1.5 w-full rounded-full bg-black/40 overflow-hidden", className)}>
      <div
        className="h-full rounded-full bg-gradient-to-r from-eclipse-orange via-eclipse-rose to-eclipse-magenta transition-[width] duration-300 ease-out"
        style={{ width: `${clamped}%` }}
      />
    </div>
  );
}
