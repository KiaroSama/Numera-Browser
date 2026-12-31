"use client";

import { useCallback, useEffect, useState } from "react";
import { Activity, Copy, KeyRound, Trash2 } from "lucide-react";
import { getAuthToken } from "@/api/client";
import { api } from "@/api/endpoints";
import { Badge, Button, Input } from "@/components/ui/primitives";
import type { TokensResponse } from "@/core/types";
import { useApp } from "@/lib/store";
import { copyToClipboard, formatRelativeTime, errorMessage } from "@/lib/utils";

const MCP_COMMAND = "Numera-Browser-cli.exe mcp";

export function ApiPanel() {
  const { notify, askConfirm } = useApp();
  const [tokens, setTokens] = useState<TokensResponse>({ tokens: [], envToken: false });
  const [tokenName, setTokenName] = useState("");
  const [mintedToken, setMintedToken] = useState<string | null>(null);
  const [mcpState, setMcpState] = useState<"idle" | "ok" | "error">("idle");

  const loadTokens = useCallback(async () => {
    try {
      setTokens(await api.getTokens());
    } catch {
      // offline
    }
  }, []);

  useEffect(() => {
    let active = true;
    api
      .getTokens()
      .then((res) => {
        if (active) {
          setTokens(res);
        }
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, []);

  const mintToken = async () => {
    const clean = tokenName.trim();
    if (!clean) {
      return;
    }
    try {
      const res = await api.createToken(clean);
      setMintedToken(res.token);
      setTokenName("");
      await loadTokens();
      notify("Token created — copy it now before leaving this view.");
    } catch (error) {
      notify(errorMessage(error, "Couldn't create token."), true);
    }
  };

  const revokeToken = (id: string, name: string) => {
    askConfirm({
      title: `Revoke "${name}"?`,
      description: "Clients using this token stop working immediately.",
      confirmLabel: "Revoke",
      danger: true,
      onConfirm: async () => {
        try {
          await api.revokeToken(id);
          await loadTokens();
          notify("Token revoked.");
        } catch (error) {
          notify(errorMessage(error, "Couldn't revoke token."), true);
        }
      },
    });
  };

  const pingMcp = async () => {
    const auth = getAuthToken();
    try {
      const resp = await fetch("/api/mcp", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          ...(auth ? { Authorization: `Bearer ${auth}` } : null),
        },
        body: JSON.stringify({ jsonrpc: "2.0", id: "dashboard-ping", method: "ping" }),
        redirect: "error",
        credentials: "omit",
        cache: "no-store",
      });
      const json = (await resp.json()) as {
        jsonrpc?: string;
        id?: string;
        result?: object;
      };
      const ok =
        resp.ok && json.jsonrpc === "2.0" && json.id === "dashboard-ping" && Boolean(json.result);
      setMcpState(ok ? "ok" : "error");
      notify(
        ok ? "MCP bridge responded." : "MCP bridge didn't respond. Check the engine and API token.",
        !ok,
      );
    } catch {
      setMcpState("error");
      notify("MCP bridge didn't respond.", true);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-[20px] font-normal text-ink">API</h1>
        <p className="mt-1 text-[13px] text-ink-2">
          Manage local bearer tokens for CLI, MCP, and scripts connected to this engine.
        </p>
      </div>

      <div className="flex gap-2 max-w-[440px]">
        <Input
          value={tokenName}
          onChange={(e) => setTokenName(e.target.value)}
          placeholder="Token name (e.g. local-agent)"
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              void mintToken();
            }
          }}
        />
        <Button variant="primary" disabled={!tokenName.trim()} onClick={() => void mintToken()}>
          New token
        </Button>
      </div>

      {mintedToken ? (
        <div className="rounded-[4px] border border-accent-text/40 bg-accent-dim p-3 space-y-2">
          <div className="text-[12px] text-ink">
            Copy this token now. You won&apos;t be able to view it again.
          </div>
          <div className="flex items-center gap-2">
            <code className="flex-1 truncate font-mono text-[12px] text-ink">{mintedToken}</code>
            <Button
              variant="outline"
              size="sm"
              onClick={() =>
                void copyToClipboard(mintedToken).then((ok) =>
                  notify(ok ? "Token copied." : "Copy failed.", !ok),
                )
              }
            >
              <Copy className="h-3.5 w-3.5" />
              Copy
            </Button>
          </div>
        </div>
      ) : null}

      <div className="space-y-2">
        <h2 className="text-[14px] font-medium text-ink">Access tokens</h2>
        {tokens.envToken ? <Badge tone="neutral">Environment token active</Badge> : null}
        <div className="divide-y divide-line-subtle border-t border-line-subtle">
          {tokens.tokens.length === 0 ? (
            <p className="py-6 text-[13px] text-ink-muted">No tokens created yet.</p>
          ) : (
            tokens.tokens.map((t) => (
              <div key={t.id} className="flex items-center justify-between py-2.5 text-[13px]">
                <div className="flex items-center gap-2 min-w-0">
                  <KeyRound className="h-3.5 w-3.5 text-ink-2 shrink-0" />
                  <span className="text-ink truncate">{t.name}</span>
                  <span className="text-[11px] text-ink-muted">
                    {formatRelativeTime(t.created)}
                  </span>
                </div>
                <Button variant="ghost" size="sm" onClick={() => revokeToken(t.id, t.name)}>
                  <Trash2 className="h-3.5 w-3.5 text-danger" />
                  Revoke
                </Button>
              </div>
            ))
          )}
        </div>
      </div>

      {/* MCP bridge parity */}
      <div className="pt-4 border-t border-line-subtle space-y-3">
        <div className="flex items-center gap-2">
          <h2 className="text-[14px] font-medium text-ink">MCP bridge</h2>
          {mcpState === "ok" ? (
            <Badge tone="ok">Connected</Badge>
          ) : mcpState === "error" ? (
            <Badge tone="danger">Unavailable</Badge>
          ) : null}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <code className="rounded-[4px] border border-line bg-card px-2.5 py-1.5 font-mono text-[12px] text-ink">
            {MCP_COMMAND}
          </code>
          <Button
            variant="outline"
            size="sm"
            onClick={() =>
              void copyToClipboard(MCP_COMMAND).then((ok) =>
                notify(ok ? "MCP command copied." : "Copy failed.", !ok),
              )
            }
          >
            <Copy className="h-3.5 w-3.5" />
            Copy command
          </Button>
          <Button variant="outline" size="sm" onClick={() => void pingMcp()}>
            <Activity className="h-3.5 w-3.5" />
            Check MCP
          </Button>
        </div>
      </div>
    </div>
  );
}
