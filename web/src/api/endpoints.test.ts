import { afterEach, describe, expect, it, vi } from "vitest";
import { api } from "./endpoints";

describe("api/endpoints full method coverage", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("dispatches every real engine endpoint cleanly", async () => {
    const fetchSpy = vi
      .spyOn(globalThis, "fetch")
      .mockImplementation(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));

    await api.getHealth();
    await api.getReady();
    await api.getConfig();
    await api.saveConfig({ default_engine: "cloak" });
    await api.getTokens();
    await api.createToken("cli");
    await api.revokeToken("t1");
    await api.search("paypal");
    await api.getCatalog();
    await api.getCatalogSection("fonts");
    await api.validateFingerprint({ name: "p1" });

    await api.listProfiles();
    await api.createProfile({ name: "p1" });
    await api.updateProfile("p1", { name: "p2" });
    await api.deleteProfile("p1", true);
    await api.deleteProfilesBulk(["p1"], false);
    await api.batchCreateProfiles([{ name: "b1" }]);
    await api.bulkUpdateProfiles(["p1"], { folder: "Work" });
    await api.importProfiles({ profiles: [] });
    await api.getProfilesHealth();
    await api.getProfileCollisions();
    await api.launchProfile("p1");
    await api.stopProfile("p1");
    await api.attachProfile("p1", true);
    await api.warmupProfile("p1", 3, "light");
    await api.alignProfile("p1");
    await api.trustProfile("p1");
    await api.probeTls("p1");
    await api.probeDns("p1");
    await api.testProfileProxy("p1");
    await api.auditProfileRemote("p1");
    await api.checkProfileIp("p1");
    await api.getProfileCapabilities("p1");
    await api.getEffectiveIdentity("p1");
    await api.regenerateIdentity("p1");
    await api.listProfilePages("p1");
    await api.getProfileCookies("p1");
    await api.importProfileCookies("p1", { cookies: [], replace: true });
    await api.exportProfileCookies("p1", "netscape");

    await api.fleetStart({ profile_ids: ["p1"] });
    await api.fleetStop({ profile_ids: ["p1"] });
    await api.fleetSync(["p1"], "navigate", "https://example.org");

    await api.listTrash();
    await api.restoreTrash("p1");
    await api.purgeTrash("p1");
    await api.emptyTrash();

    await api.createFolder("Work");
    await api.renameFolder("Work", "Team");
    await api.deleteFolder("Team");

    await api.listProxies();
    await api.addProxiesText("127.0.0.1:8080");
    await api.updateProxy("px1", { label: "EU" });
    await api.deleteProxy("px1");
    await api.deleteProxies(["px1"]);
    await api.testProxy("px1");
    await api.testProxies(["px1"]);
    await api.rotateProxy("px1");
    await api.rotateProxies(["px1"]);
    await api.archiveProxies(["px1"], true);
    await api.exportProxies(["px1"]);
    await api.assignProxies();

    await api.listExtensions();
    await api.installExtension("https://example.org/ext.crx");

    await api.getEngines();
    await api.getCloakAcquisition();
    await api.runCloakAcquisition({ offer_id: "o1", consent: true, expected_version: "1.0.0" });
    await api.getScraplingStatus();
    await api.listScraplingTools();
    await api.runScraplingTool("fetch", { url: "https://example.org" });
    await api.extractScrapling({ url: "https://example.org" });
    await api.cancelScraplingExtraction("job-1");
    await api.checkScraplingUpdates();
    await api.applyScraplingUpdates({ version: "0.5.4" });
    await api.saveScraplingUpdateConfig({ auto: false });

    await api.listSchedules();
    await api.createSchedule({
      profileId: "p1",
      everyHours: 6,
      minutes: 5,
      preset: "default",
      enabled: true,
    });
    await api.updateSchedule("s1", { enabled: false });
    await api.deleteSchedule("s1");
    await api.listWorkflows();
    await api.saveWorkflow({ name: "wf1" });
    await api.deleteWorkflow("wf1");
    await api.runWorkflow("wf1");
    await api.listWorkflowRuns();
    await api.cancelWorkflowRun("r1");
    await api.getWorkflowRunResults("r1");
    await api.exportWorkflowRun("r1");

    await api.getCacheInventory();
    await api.cleanCache(["tmp"]);
    await api.cleanCache();

    await api.checkUpdates("app");
    await api.getUpdatePreferences();
    await api.saveUpdatePreferences({
      app_auto_update: true,
      browser_core_auto_update: false,
      clean_old_versions_on_update: true,
    });
    Object.defineProperty(window, "__NUMERA_UPDATES__", {
      value: { endpoint: "http://127.0.0.1:4567", token: "a".repeat(40) },
      configurable: true,
    });
    await api.applyUpdates({ channel: "all", clean_old: true, offerId: "off-1" });
    delete window.__NUMERA_UPDATES__;

    expect(fetchSpy).toHaveBeenCalledTimes(93);
  });
});

describe("fleet API contract", () => {
  it("maps the UI Run action to the engine's launch operation", async () => {
    const fetchSpy = vi.spyOn(globalThis, "fetch").mockResolvedValue(
      new Response(
        JSON.stringify({
          action: "launch",
          outcome: "succeeded",
          exit_code: 0,
          summary: { total: 1, succeeded: 1, failed: 0, unknown: 0 },
          results: [{ profile_id: "local-qa", ok: true, error: null }],
        }),
        { status: 200 },
      ),
    );
    try {
      await api.fleetSync(["local-qa"], "start");
      const [, init] = fetchSpy.mock.calls[0]!;
      expect(JSON.parse(String(init?.body))).toEqual({
        profile_ids: ["local-qa"],
        action: "launch",
        url: null,
      });
    } finally {
      fetchSpy.mockRestore();
    }
  });
});
