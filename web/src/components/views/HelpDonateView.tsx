"use client";

import { Copy, ExternalLink } from "lucide-react";
import { openExternalUrl } from "@/api/client";
import { Button } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { copyToClipboard } from "@/lib/utils";

const REPO = "https://github.com/KiaroSama/Numera-Browser";

const WALLETS: ReadonlyArray<[string, string, string]> = [
  ["Bitcoin (BTC)", "Bitcoin", "bc1qmth5m03pu5hujw5xw5jmywam3jj3sqwqupesdt"],
  ["USDT, BNB, USDC, etc.", "BEP20", "0x0Bd0BA443a8B9cf15922bf7f0Bb0a4b495fD06Ef"],
  ["USDT, TRX, USDC, etc.", "TRC20", "TWBA3xFTqgZAeAYMxqo85xWnzvty3DcAhw"],
  ["Ethereum (ETH)", "ERC20", "0x0Bd0BA443a8B9cf15922bf7f0Bb0a4b495fD06Ef"],
  ["TON", "TON", "UQCN8Umo_OfOWqImZetQsrNStPcmLkMAKajFyiCOhso23NDb"],
  ["Litecoin (LTC)", "LTC", "ltc1qntqnnrunadurnw4cshv3qgspywrueyyeyngwuy"],
  ["Solana (SOL)", "Solana", "7B2wkczUjmkDhETwQuknBL8sUsbuV7nErxc317TmQuwR"],
  ["Polygon (POL)", "Polygon", "0x0Bd0BA443a8B9cf15922bf7f0Bb0a4b495fD06Ef"],
];

export function HelpDonateView() {
  const { engineVersion, notify } = useApp();

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[820px] space-y-8">
        <section className="space-y-3">
          <div className="flex items-baseline justify-between gap-4">
            <h1 className="text-[20px] font-normal text-ink">Help &amp; Documentation</h1>
            <span className="text-[12px] text-ink-muted tabular-nums">
              Numera Browser v{engineVersion}
            </span>
          </div>
          <p className="text-[13px] text-ink-2">
            Wait for Engine online, then create and run a profile. The GUI, CLI, HTTP API, and MCP
            tools share the same local engine. Press{" "}
            <kbd className="rounded-[3px] border border-line bg-card px-1.5 py-0.5 text-[11px] text-ink">
              Ctrl+K
            </kbd>{" "}
            to open the command palette.
          </p>
          <div className="flex flex-wrap gap-2 pt-1">
            {(
              [
                ["GitHub repository", REPO],
                ["Documentation", `${REPO}#readme`],
                ["Releases", `${REPO}/releases`],
                ["Issue tracker", `${REPO}/issues`],
              ] as const
            ).map(([label, url]) => (
              <Button
                key={label}
                variant="outline"
                size="sm"
                onClick={() => void openExternalUrl(url)}
              >
                <ExternalLink className="h-3.5 w-3.5" />
                {label}
              </Button>
            ))}
          </div>
        </section>

        <section className="space-y-3">
          <h2 className="text-[16px] font-normal text-ink pb-2 border-b border-line-subtle">
            Support &amp; Donate
          </h2>
          <p className="text-[13px] text-ink-2">
            Optional donations help fund ongoing maintenance and signed releases. Match the network
            before sending.
          </p>
          <div className="divide-y divide-line-subtle">
            {WALLETS.map(([currency, network, address]) => (
              <div
                key={network}
                className="flex flex-wrap items-center justify-between gap-3 py-3 text-[13px]"
              >
                <div className="min-w-[180px]">
                  <div className="text-ink">{currency}</div>
                  <div className="text-[11px] text-ink-muted">{network}</div>
                </div>
                <div className="flex items-center gap-2 min-w-0">
                  <code className="text-[12px] font-mono text-ink-row truncate max-w-[380px]">
                    {address}
                  </code>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() =>
                      void copyToClipboard(address).then((ok) =>
                        notify(ok ? `${network} address copied.` : "Copy failed.", !ok),
                      )
                    }
                  >
                    <Copy className="h-3.5 w-3.5" />
                    Copy
                  </Button>
                </div>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}
