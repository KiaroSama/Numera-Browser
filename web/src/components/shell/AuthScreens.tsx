"use client";

import { useRef, useState } from "react";
import type { FormEvent } from "react";
import { AlertTriangle, KeyRound, RefreshCw } from "lucide-react";
import { setAuthToken } from "@/api/client";
import { Button, Input } from "@/components/ui/primitives";
import { useNativeInputSync } from "@/lib/native-input";
import { useApp } from "@/lib/store";

export function LockedScreen() {
  const { refreshAll } = useApp();
  const [token, setToken] = useState("");
  const [loading, setLoading] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useNativeInputSync(inputRef, "input", setToken);

  const onSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const raw = (inputRef.current?.value ?? token).trim();
    setLoading(true);
    setAuthToken(raw);
    await refreshAll();
    setLoading(false);
  };

  return (
    <div className="flex-1 flex items-center justify-center bg-canvas p-6">
      <form
        onSubmit={(e) => void onSubmit(e)}
        className="w-full max-w-[400px] rounded-[6px] border border-line bg-card p-6 space-y-4"
      >
        <div className="flex items-center gap-2.5">
          <KeyRound className="h-5 w-5 text-accent-text" />
          <h1 className="text-[16px] font-medium text-ink">Unlock local engine</h1>
        </div>
        <p className="text-[13px] text-ink-2">
          Enter your Numera API token to connect to this browser engine.
        </p>
        <Input
          ref={inputRef}
          id="form-token"
          type="password"
          value={token}
          onChange={(e) => setToken(e.target.value)}
          placeholder="Paste bearer token"
          autoFocus
        />
        <Button
          type="submit"
          data-action="unlock"
          variant="primary"
          loading={loading}
          className="w-full"
        >
          Unlock engine
        </Button>
      </form>
    </div>
  );
}

export function StartupErrorScreen() {
  const { startupError, refreshAll } = useApp();
  const [retrying, setRetrying] = useState(false);

  const retry = async () => {
    setRetrying(true);
    await refreshAll();
    setRetrying(false);
  };

  return (
    <div className="flex-1 flex items-center justify-center bg-canvas p-6">
      <div className="w-full max-w-[440px] rounded-[6px] border border-line bg-card p-6 space-y-4">
        <div className="flex items-center gap-2.5">
          <AlertTriangle className="h-5 w-5 text-warn" />
          <h1 className="text-[16px] font-medium text-ink">Engine unavailable</h1>
        </div>
        <p className="text-[13px] text-ink-2">
          {startupError || "Could not connect to the local Numera engine."}
        </p>
        <Button variant="primary" loading={retrying} onClick={() => void retry()}>
          <RefreshCw className="h-3.5 w-3.5" />
          Retry connection
        </Button>
      </div>
    </div>
  );
}
