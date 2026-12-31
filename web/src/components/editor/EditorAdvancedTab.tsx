"use client";

import { useMemo, useState } from "react";
import { Copy } from "lucide-react";
import { FontsModal, LanguagesModal } from "@/components/editor/PickerModals";
import { Button, Input, Segmented, Select, Switch } from "@/components/ui/primitives";
import { formatAcceptLanguage, webglRenderers } from "@/core";
import type { ProfileRecord } from "@/core/types";
import { useApp } from "@/lib/store";
import { copyToClipboard } from "@/lib/utils";

/**
 * GoLogin-exact Advanced tab: Navigator, Fonts, Mask Media Devices, Hardware.
 * Full-width hairline section dividers and flat segmented controls.
 */
export function EditorAdvancedTab({
  draft,
  update,
}: {
  draft: ProfileRecord;
  update: (patch: Partial<ProfileRecord>) => void;
}) {
  const { catalogs, metadata, notify } = useApp();
  const [fontsOpen, setFontsOpen] = useState(false);
  const [langsOpen, setLangsOpen] = useState(false);

  const ipBased = new Set(draft.ipBased ?? []);
  const langsAuto = ipBased.has("languages");
  const fontsMasked = (draft.fonts || "Masked") !== "Real";

  const resolutions =
    draft.os === "Android"
      ? (catalogs?.presets.androidResolutions ?? ["390x844", "412x915"])
      : (catalogs?.presets.desktopResolutions ?? [
          "1280x720",
          "1920x1080",
          "2560x1440",
          "3440x1440",
        ]);
  const cpuList = catalogs?.presets.cpuThreads ?? [2, 4, 6, 8, 12, 16, 24, 32];
  const ramList = catalogs?.presets.ramOptions ?? [4, 8, 16, 32, 64];
  const versions = catalogs?.presets.browserVersions ?? metadata.versions;

  const webglMap = catalogs?.webgl;
  const vendors = useMemo(
    () =>
      Object.keys(
        webglMap ?? { "Google Inc. (NVIDIA)": [], "Google Inc. (Intel)": [], "Apple Inc.": [] },
      ),
    [webglMap],
  );
  const renderers = useMemo(() => {
    const fromWasm = webglRenderers(draft.webglVendor);
    if (fromWasm.length > 0) {
      return fromWasm;
    }
    return webglMap?.[draft.webglVendor] ?? [draft.webglRenderer];
  }, [webglMap, draft.webglRenderer, draft.webglVendor]);

  const fontCatalog = catalogs?.fonts;
  const selectedFonts = useMemo(
    () =>
      draft.fontList
        ? draft.fontList
            .split(",")
            .map((s) => s.trim())
            .filter(Boolean)
        : (fontCatalog?.slice(0, 149) ?? []),
    [fontCatalog, draft.fontList],
  );

  const toggleLangAuto = () => {
    const next = new Set(ipBased);
    if (next.has("languages")) {
      next.delete("languages");
    } else {
      next.add("languages");
    }
    update({ ipBased: Array.from(next) });
  };

  return (
    <div className="max-w-[580px] space-y-8 pb-10">
      {/* Navigator */}
      <section className="space-y-4">
        <h3 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
          Navigator
        </h3>
        <div className="grid grid-cols-1 sm:grid-cols-[1fr_160px] gap-3">
          <div className="space-y-1.5">
            <label className="text-[12px] text-ink-2">User-Agent</label>
            <div className="flex gap-1.5">
              <Input
                value={draft.userAgent}
                onChange={(e) => update({ userAgent: e.target.value })}
              />
              <button
                type="button"
                aria-label="Copy User-Agent"
                onClick={() =>
                  void copyToClipboard(draft.userAgent).then((ok) =>
                    notify(ok ? "User-Agent copied." : "Copy failed.", !ok),
                  )
                }
                className="h-[34px] w-[34px] shrink-0 rounded-[4px] border border-control inline-flex items-center justify-center text-ink-2 hover:bg-hover hover:text-ink cursor-pointer"
              >
                <Copy className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
          <div className="space-y-1.5">
            <label className="text-[12px] text-ink-2">Browser version</label>
            <Select
              value={draft.browserVersion}
              onChange={(e) => update({ browserVersion: e.target.value })}
            >
              {versions.map((v) => (
                <option key={v} value={v}>
                  Chrome {v}
                </option>
              ))}
            </Select>
          </div>
        </div>

        <div className="space-y-1.5 max-w-[300px]">
          <label className="text-[12px] text-ink-2">Screen Resolution</label>
          <Select value={draft.screen} onChange={(e) => update({ screen: e.target.value })}>
            {resolutions.map((r) => (
              <option key={r} value={r}>
                {r}
              </option>
            ))}
          </Select>
        </div>

        <div className="space-y-1.5">
          <label className="text-[12px] text-ink-2">Languages</label>
          <div className="flex flex-wrap items-center gap-3">
            <Input
              disabled={langsAuto}
              readOnly
              value={langsAuto ? "Automatic" : draft.acceptLanguage || draft.locale}
              className="max-w-[300px]"
            />
            <Switch
              checked={langsAuto}
              onCheckedChange={toggleLangAuto}
              label="Languages based on IP"
            />
            <span className="text-[13px] text-ink-2">Based on IP</span>
            {!langsAuto ? (
              <Button variant="outline" size="sm" onClick={() => setLangsOpen(true)}>
                Edit
              </Button>
            ) : null}
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3 max-w-[300px]">
          <div className="space-y-1.5">
            <label className="text-[12px] text-ink-2">CPU Threads</label>
            <Select
              value={String(draft.cores)}
              onChange={(e) => update({ cores: Number(e.target.value) })}
            >
              {cpuList.map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </Select>
          </div>
          <div className="space-y-1.5">
            <label className="text-[12px] text-ink-2">RAM (GB)</label>
            <Select
              value={String(draft.memory)}
              onChange={(e) => update({ memory: Number(e.target.value) })}
            >
              {ramList.map((r) => (
                <option key={r} value={r}>
                  {r}
                </option>
              ))}
            </Select>
          </div>
        </div>

        <div className="flex items-center gap-3">
          <Switch
            checked={Boolean(draft.dnt)}
            onCheckedChange={(dnt) => update({ dnt })}
            label="Do not track"
          />
          <span className="text-[13px] text-ink">Do not track</span>
        </div>
      </section>

      {/* Fonts */}
      <section className="space-y-3">
        <h3 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">Fonts</h3>
        <div className="flex items-center gap-3">
          <Switch
            checked={fontsMasked}
            onCheckedChange={(on) => update({ fonts: on ? "Masked" : "Real" })}
            label="Enable fonts list masking"
          />
          <span className="text-[13px] text-ink">Enable fonts list masking</span>
        </div>
        {fontsMasked ? (
          <div className="space-y-2 pt-1">
            <div className="text-[12px] text-ink-2 space-y-0.5">
              {selectedFonts.slice(0, 8).map((f) => (
                <div key={f}>{f}</div>
              ))}
              {selectedFonts.length > 8 ? (
                <button
                  type="button"
                  onClick={() => setFontsOpen(true)}
                  className="text-accent-text hover:underline cursor-pointer"
                >
                  ...and {selectedFonts.length - 8} more
                </button>
              ) : null}
            </div>
            <Button variant="primary" size="sm" onClick={() => setFontsOpen(true)}>
              Edit
            </Button>
          </div>
        ) : null}
      </section>

      {/* Mask Media Devices */}
      <section className="space-y-3">
        <h3 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
          Mask media devices
        </h3>
        <div className="grid grid-cols-3 gap-3 max-w-[340px]">
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Video Inputs</label>
            <Input
              type="number"
              min={0}
              max={8}
              value={draft.mediaVideo ?? 1}
              onChange={(e) => update({ mediaVideo: Number(e.target.value) || 0 })}
            />
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Audio Inputs</label>
            <Input
              type="number"
              min={0}
              max={8}
              value={draft.mediaAudio ?? 1}
              onChange={(e) => update({ mediaAudio: Number(e.target.value) || 0 })}
            />
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Audio Outputs</label>
            <Input
              type="number"
              min={0}
              max={8}
              value={draft.mediaSpeakers ?? 1}
              onChange={(e) => update({ mediaSpeakers: Number(e.target.value) || 0 })}
            />
          </div>
        </div>
      </section>

      {/* Hardware */}
      <section className="space-y-4">
        <h3 className="text-[14px] font-medium text-ink pb-2 border-b border-line-subtle">
          Hardware
        </h3>
        <div className="space-y-1.5">
          <div className="text-[12px] text-ink-2">Canvas</div>
          <Segmented
            value={(draft.canvas || "Noise") as "Noise" | "Off" | "Block"}
            options={[
              { value: "Noise", label: "Noise" },
              { value: "Off", label: "Off" },
              { value: "Block", label: "Block" },
            ]}
            onChange={(canvas) => update({ canvas })}
          />
        </div>
        <div className="space-y-1.5">
          <div className="text-[12px] text-ink-2">Client Rects</div>
          <Segmented
            value={(draft.clientRects || "Off") as "Noise" | "Off"}
            options={[
              { value: "Noise", label: "Noise" },
              { value: "Off", label: "Off" },
            ]}
            onChange={(clientRects) => update({ clientRects })}
          />
        </div>
        <div className="space-y-1.5">
          <div className="text-[12px] text-ink-2">Audio Context</div>
          <Segmented
            value={(draft.audio || "Noise") as "Noise" | "Off"}
            options={[
              { value: "Noise", label: "Noise" },
              { value: "Off", label: "Off" },
            ]}
            onChange={(audio) => update({ audio })}
          />
        </div>
        <div className="space-y-1.5">
          <div className="text-[12px] text-ink-2">WebGL Image</div>
          <Segmented
            value={(draft.webglImage || "Off") as "Noise" | "Off"}
            options={[
              { value: "Noise", label: "Noise" },
              { value: "Off", label: "Off" },
            ]}
            onChange={(webglImage) => update({ webglImage })}
          />
        </div>

        <div className="space-y-1.5">
          <label className="text-[12px] text-ink-2">WebGL Vendor</label>
          <Select
            value={draft.webglVendor}
            onChange={(e) => {
              const vendor = e.target.value;
              const nextRenderers = webglRenderers(vendor);
              update({
                webglVendor: vendor,
                webglRenderer: nextRenderers[0] ?? catalogs?.webgl[vendor]?.[0] ?? "",
              });
            }}
          >
            {vendors.map((v) => (
              <option key={v} value={v}>
                {v}
              </option>
            ))}
          </Select>
        </div>

        <div className="space-y-1.5">
          <label className="text-[12px] text-ink-2">WebGL Renderer</label>
          <Select
            value={draft.webglRenderer}
            onChange={(e) => update({ webglRenderer: e.target.value })}
          >
            {renderers.map((r) => (
              <option key={r} value={r}>
                {r}
              </option>
            ))}
          </Select>
        </div>
      </section>

      <LanguagesModal
        open={langsOpen}
        onOpenChange={setLangsOpen}
        selected={(draft.locale || "en-US")
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean)}
        onSave={(codes) =>
          update({
            locale: codes[0] ?? "en-US",
            acceptLanguage: formatAcceptLanguage(codes),
          })
        }
      />
      <FontsModal
        open={fontsOpen}
        onOpenChange={setFontsOpen}
        selected={selectedFonts}
        onSave={(fonts) => update({ fontList: fonts.join(", ") })}
      />
    </div>
  );
}
