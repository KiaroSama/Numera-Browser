"use client";

import { useState } from "react";
import { Download, ShieldAlert } from "lucide-react";
import { api } from "@/api/endpoints";
import { Badge, Button } from "@/components/ui/primitives";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

interface CloakOffer {
  available?: boolean;
  installed?: boolean;
  version?: string;
  offer_id?: string;
  reason?: string | null;
}

export function CloakAcquisition() {
  const { notify } = useApp();
  const [offer, setOffer] = useState<CloakOffer | null>(null);
  const [approved, setApproved] = useState(false);
  const [busy, setBusy] = useState(false);

  const review = async () => {
    setBusy(true);
    setApproved(false);
    try {
      const res = (await api.getCloakAcquisition()) as CloakOffer;
      setOffer(res);
    } catch (error) {
      notify(errorMessage(error, "Couldn't inspect CloakBrowser offer."), true);
    } finally {
      setBusy(false);
    }
  };

  const acquire = async () => {
    if (!offer?.offer_id || !approved) {
      return;
    }
    setBusy(true);
    try {
      await api.runCloakAcquisition({
        offer_id: offer.offer_id,
        consent: true,
        expected_version: offer.version ?? "",
      });
      setOffer(null);
      setApproved(false);
      notify("CloakBrowser acquisition completed.");
    } catch (error) {
      notify(errorMessage(error, "CloakBrowser acquisition failed."), true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="rounded-[6px] border border-line bg-card p-4 space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <ShieldAlert className="h-4 w-4 text-accent-text" />
          <h3 className="text-[14px] font-medium text-ink">CloakBrowser vendor acquisition</h3>
          {offer?.installed ? <Badge tone="ok">Installed</Badge> : null}
        </div>
        <Button variant="outline" size="sm" loading={busy} onClick={() => void review()}>
          Review offer
        </Button>
      </div>

      {offer ? (
        <div className="space-y-3 text-[13px] pt-2 border-t border-line-subtle">
          <div className="text-ink-2">
            Version: <span className="text-ink">{offer.version ?? "—"}</span>
            {offer.reason ? ` · ${offer.reason}` : ""}
          </div>
          {offer.available ? (
            <>
              <label className="flex items-center gap-2 cursor-pointer text-ink-row">
                <input
                  type="checkbox"
                  checked={approved}
                  onChange={(e) => setApproved(e.target.checked)}
                  className="h-3.5 w-3.5 accent-[var(--gl-cta)]"
                />
                <span>I authorize downloading this vendor browser build.</span>
              </label>
              <Button
                variant="primary"
                size="sm"
                loading={busy}
                disabled={!approved}
                onClick={() => void acquire()}
              >
                <Download className="h-3.5 w-3.5" />
                Download CloakBrowser
              </Button>
            </>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
