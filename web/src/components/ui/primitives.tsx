"use client";

import { forwardRef } from "react";
import type {
  ButtonHTMLAttributes,
  InputHTMLAttributes,
  ReactNode,
  SelectHTMLAttributes,
  TextareaHTMLAttributes,
} from "react";
import {
  Dialog as RadixDialog,
  DropdownMenu as RadixMenu,
  Switch as RadixSwitch,
  Tooltip as RadixTooltip,
} from "radix-ui";
import { Loader2, X } from "lucide-react";
import { cn } from "@/lib/utils";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "outline" | "accentOutline" | "ghost" | "danger";
  size?: "sm" | "md" | "lg";
  loading?: boolean;
}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant = "outline", size = "md", loading, disabled, children, ...props }, ref) => {
    const styles: Record<string, string> = {
      primary: "bg-accent text-white hover:bg-accent-hover border border-transparent shadow-none",
      outline: "bg-transparent text-ink-row border border-control hover:bg-hover hover:text-ink",
      accentOutline:
        "bg-transparent text-accent-text border border-accent-text/55 hover:bg-accent-dim",
      ghost: "bg-transparent text-ink-2 border border-transparent hover:bg-hover hover:text-ink",
      danger: "bg-danger/15 text-danger border border-danger/35 hover:bg-danger/25",
    };
    const sizes: Record<string, string> = {
      sm: "h-7 px-2.5 text-[12px] rounded-[4px] gap-1.5",
      md: "h-8 px-3.5 text-[13px] rounded-[4px] gap-1.5",
      lg: "h-10 px-4 text-[14px] rounded-[4px] gap-2",
    };
    return (
      <button
        ref={ref}
        // oxlint-disable-next-line react/button-has-type -- defaults to "button"
        type={props.type ?? "button"}
        disabled={disabled || loading}
        className={cn(
          "inline-flex items-center justify-center font-normal whitespace-nowrap transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed",
          styles[variant],
          sizes[size],
          className,
        )}
        {...props}
      >
        {loading ? <Loader2 className="h-3.5 w-3.5 animate-spin" aria-hidden="true" /> : null}
        {children}
      </button>
    );
  },
);
Button.displayName = "Button";

export type InputProps = InputHTMLAttributes<HTMLInputElement>;

export const Input = forwardRef<HTMLInputElement, InputProps>(({ className, ...props }, ref) => (
  <input
    ref={ref}
    className={cn(
      "h-[34px] w-full rounded-[4px] border border-control bg-transparent px-3 text-[13px] text-ink placeholder:text-ink-muted focus:border-accent-text focus:outline-none disabled:opacity-55 disabled:cursor-not-allowed",
      className,
    )}
    {...props}
  />
));
Input.displayName = "Input";

export type TextareaProps = TextareaHTMLAttributes<HTMLTextAreaElement>;

export const Textarea = forwardRef<HTMLTextAreaElement, TextareaProps>(
  ({ className, ...props }, ref) => (
    <textarea
      ref={ref}
      className={cn(
        "w-full rounded-[4px] border border-control bg-transparent px-3 py-2 text-[13px] text-ink placeholder:text-ink-muted focus:border-accent-text focus:outline-none disabled:opacity-55",
        className,
      )}
      {...props}
    />
  ),
);
Textarea.displayName = "Textarea";

export type SelectProps = SelectHTMLAttributes<HTMLSelectElement>;

export const Select = forwardRef<HTMLSelectElement, SelectProps>(
  ({ className, children, ...props }, ref) => (
    <select
      ref={ref}
      className={cn(
        "h-[34px] w-full rounded-[4px] border border-control bg-panel px-2.5 text-[13px] text-ink focus:border-accent-text focus:outline-none disabled:opacity-55 cursor-pointer",
        className,
      )}
      {...props}
    >
      {children}
    </select>
  ),
);
Select.displayName = "Select";

export function Switch({
  checked,
  onCheckedChange,
  disabled,
  id,
  label,
}: {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  disabled?: boolean;
  id?: string;
  label?: string;
}) {
  return (
    <RadixSwitch.Root
      id={id}
      checked={checked}
      disabled={disabled}
      onCheckedChange={onCheckedChange}
      aria-label={label}
      className={cn(
        "relative inline-flex h-[20px] w-[36px] shrink-0 items-center rounded-full border transition-colors cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed",
        checked ? "bg-accent border-accent" : "bg-card border-control",
      )}
    >
      <RadixSwitch.Thumb
        className={cn(
          "block h-[14px] w-[14px] rounded-full bg-white transition-transform",
          checked ? "translate-x-[18px]" : "translate-x-[2px]",
        )}
      />
    </RadixSwitch.Root>
  );
}

/** GoLogin-style flat outlined segmented control (e.g. Noise | Off | Block). */
export function Segmented<T extends string>({
  value,
  options,
  onChange,
  className,
}: {
  value: T;
  options: Array<{ value: T; label: string }>;
  onChange: (next: T) => void;
  className?: string;
}) {
  return (
    <div
      role="radiogroup"
      className={cn("inline-flex rounded-[4px] border border-control overflow-hidden", className)}
    >
      {options.map((opt, idx) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            role="radio"
            aria-checked={active}
            onClick={() => onChange(opt.value)}
            className={cn(
              "h-[32px] px-4 text-[13px] font-normal whitespace-nowrap transition-colors cursor-pointer",
              idx > 0 && "border-l border-control",
              active
                ? "bg-accent-dim text-accent-text border-accent-text/60"
                : "bg-transparent text-ink-2 hover:bg-hover hover:text-ink",
            )}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export function Dialog({
  open,
  onOpenChange,
  title,
  description,
  children,
  widthClass = "max-w-[520px]",
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description?: string;
  children: ReactNode;
  widthClass?: string;
}) {
  return (
    <RadixDialog.Root open={open} onOpenChange={onOpenChange}>
      <RadixDialog.Portal>
        <RadixDialog.Overlay className="fixed inset-0 z-50 bg-black/55" />
        <RadixDialog.Content
          className={cn(
            "fixed left-1/2 top-1/2 z-50 w-[92vw] -translate-x-1/2 -translate-y-1/2 rounded-[6px] border border-line bg-panel text-ink p-5 shadow-[var(--menu-shadow)] max-h-[88vh] flex flex-col",
            widthClass,
          )}
        >
          <div className="flex items-start justify-between gap-4 pb-3 border-b border-line-subtle">
            <div>
              <RadixDialog.Title className="text-[16px] font-medium text-ink">
                {title}
              </RadixDialog.Title>
              {description ? (
                <RadixDialog.Description className="mt-1 text-[13px] text-ink-2">
                  {description}
                </RadixDialog.Description>
              ) : null}
            </div>
            <RadixDialog.Close
              aria-label="Close dialog"
              className="rounded-[4px] p-1 text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
            >
              <X className="h-4 w-4" />
            </RadixDialog.Close>
          </div>
          <div className="mt-4 overflow-y-auto flex-1 min-h-0">{children}</div>
        </RadixDialog.Content>
      </RadixDialog.Portal>
    </RadixDialog.Root>
  );
}

export function Badge({
  children,
  tone = "neutral",
  className,
}: {
  children: ReactNode;
  tone?: "neutral" | "accent" | "ok" | "warn" | "danger";
  className?: string;
}) {
  const tones: Record<string, string> = {
    neutral: "bg-card text-ink-2 border-line",
    accent: "bg-accent-dim text-accent-text border-accent-text/30",
    ok: "bg-ok/12 text-ok border-ok/30",
    warn: "bg-warn/12 text-warn border-warn/30",
    danger: "bg-danger/12 text-danger border-danger/30",
  };
  return (
    <span
      className={cn(
        "inline-flex items-center rounded-[4px] border px-1.5 py-0.5 text-[11px] font-normal leading-4 whitespace-nowrap",
        tones[tone],
        className,
      )}
    >
      {children}
    </span>
  );
}

export function Hint({ label, children }: { label: string; children: ReactNode }) {
  return (
    <RadixTooltip.Root delayDuration={250}>
      <RadixTooltip.Trigger asChild>{children}</RadixTooltip.Trigger>
      <RadixTooltip.Portal>
        <RadixTooltip.Content
          sideOffset={6}
          className="z-[90] rounded-[4px] border border-line bg-elev px-2 py-1 text-[12px] text-ink shadow-[var(--menu-shadow)]"
        >
          {label}
        </RadixTooltip.Content>
      </RadixTooltip.Portal>
    </RadixTooltip.Root>
  );
}

export function Spinner({ className }: { className?: string }) {
  return <Loader2 className={cn("h-4 w-4 animate-spin text-accent-text", className)} />;
}

export { RadixMenu as DropdownMenu, RadixTooltip as Tooltip };
