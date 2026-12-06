import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "../../lib/utils";

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-xl text-sm font-semibold tracking-wide transition-all duration-150 disabled:pointer-events-none disabled:opacity-40 active:scale-[0.97]",
  {
    variants: {
      variant: {
        primary:
          "bg-gradient-to-r from-eclipse-orange via-eclipse-rose to-eclipse-magenta text-black shadow-[0_0_24px_rgba(255,61,127,0.35)] hover:shadow-[0_0_36px_rgba(255,61,127,0.55)] hover:brightness-110",
        secondary:
          "bg-eclipse-surface-2 text-zinc-100 border border-eclipse-border hover:bg-eclipse-border/60",
        ghost: "text-zinc-300 hover:text-white hover:bg-white/5",
        outline:
          "border border-eclipse-border text-zinc-200 hover:border-eclipse-rose/60 hover:text-white",
        danger: "bg-red-600/90 text-white hover:bg-red-500",
      },
      size: {
        sm: "h-8 px-3 text-xs",
        md: "h-10 px-5",
        lg: "h-12 px-7 text-base",
        icon: "h-10 w-10",
      },
    },
    defaultVariants: { variant: "primary", size: "md" },
  },
);

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, ...props }, ref) => (
    <button ref={ref} className={cn(buttonVariants({ variant, size }), className)} {...props} />
  ),
);
Button.displayName = "Button";
