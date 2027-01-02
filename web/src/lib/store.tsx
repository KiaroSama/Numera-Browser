"use client";

import { createContext, useCallback, useContext, useEffect, useRef, useState } from "react";
import type { Dispatch, ReactNode, SetStateAction } from "react";
import { ApiError } from "@/api/client";
import { api } from "@/api/endpoints";
import { loadCore, newProfile as makeLocalProfile, getMetadata } from "@/core";
import type { OwnedPageRecord } from "@/core/api-types";
import type {
  AppConfig,
  CoreCatalogs,
  CoreMetadata,
  DefaultProfileSettings,
  ExtensionRecord,
  ProfileRecord,
  ProxyRecord,
  SettingsTabId,
  ThemePref,
  ToastItem,
  TrashRecord,
  ViewId,
} from "@/core/types";
import { useTheme } from "@/lib/theme";
import { errorMessage } from "@/lib/utils";

const DEFAULT_COLUMNS = ["tags", "folders", "os", "engine", "audit", "lastActive"];
const COLUMNS_KEY = "numera.columns";
const SIDEBAR_KEY = "numera.sidebarCollapsed";

export const DEFAULT_PROFILE_SETTINGS: DefaultProfileSettings = {
  osPreset: "win11",
  browserVersion: "158.0.0.0",
  screen: "1920x1080",
  minScreen: "1280x720",
  maxScreen: "3440x1440",
  nameTemplate: "profile {number from 1}",
  language: "en-US",
  startUrlMode: "continue",
  proxyMode: "none",
  dns: "",
  launchArgs: "",
  bookmarks: "",
  disableImages: false,
  disableVideoAutoplay: false,
};

export interface ConfirmState {
  title: string;
  description: string;
  confirmLabel: string;
  danger?: boolean;
  onConfirm: () => Promise<void> | void;
}

export interface AppContextValue {
  ready: boolean;
  authRequired: boolean;
  startupError: string | null;
  engineOnline: boolean;
  engineVersion: string;
  coreLoaded: boolean;
  metadata: CoreMetadata;
  catalogs: CoreCatalogs | null;

  view: ViewId;
  setView: (v: ViewId) => void;
  settingsTab: SettingsTabId;
  setSettingsTab: (t: SettingsTabId) => void;
  sidebarCollapsed: boolean;
  toggleSidebar: () => void;

  themePref: ThemePref;
  resolvedTheme: "light" | "dark";
  setThemePref: (p: ThemePref) => void;
  toggleTheme: () => void;

  config: AppConfig;
  profiles: Array<ProfileRecord>;
  proxies: Array<ProxyRecord>;
  extensions: Array<ExtensionRecord>;
  trash: Array<TrashRecord>;
  defaultProfile: DefaultProfileSettings;
  setDefaultProfile: Dispatch<SetStateAction<DefaultProfileSettings>>;

  activeFolder: string;
  setActiveFolder: (folder: string) => void;
  columns: Array<string>;
  setColumns: (cols: Array<string>) => void;
  selectedIds: Set<string>;
  toggleSelect: (id: string) => void;
  selectAll: (ids: Array<string>) => void;
  clearSelection: () => void;

  drawerProfileId: string | null;
  setDrawerProfileId: (id: string | null) => void;
  editorDraft: ProfileRecord | null;
  openNewProfile: () => void;
  openEditProfile: (p: ProfileRecord) => void;
  closeEditor: () => void;
  setEditorDraft: Dispatch<SetStateAction<ProfileRecord | null>>;

  commandOpen: boolean;
  setCommandOpen: (open: boolean) => void;
  columnModalOpen: boolean;
  setColumnModalOpen: (open: boolean) => void;
  importModalOpen: boolean;
  setImportModalOpen: (open: boolean) => void;
  confirmState: ConfirmState | null;
  askConfirm: (state: ConfirmState) => void;
  closeConfirm: () => void;

  toasts: Array<ToastItem>;
  notify: (text: string, error?: boolean, undo?: () => void) => void;
  dismissToast: (id: number) => void;

  refreshAll: () => Promise<void>;
  refreshProfiles: () => Promise<void>;
  refreshProxies: () => Promise<void>;
  refreshTrash: () => Promise<void>;
  refreshExtensions: () => Promise<void>;
  ownedPages: Record<string, Array<OwnedPageRecord>>;
  ownedPageStatus: Record<string, string>;
  loadingPagesFor: string | null;
  loadOwnedPages: (profileId: string) => Promise<void>;
  createMultipleProfiles: (count: number) => Promise<void>;
  saveEditorProfile: (draft: ProfileRecord) => Promise<void>;
  updateProfileField: (id: string, patch: Partial<ProfileRecord>, msg?: string) => Promise<void>;
  launchProfile: (id: string) => Promise<void>;
  stopProfile: (id: string) => Promise<void>;
  deleteProfile: (id: string) => Promise<void>;
  cloneProfile: (id: string) => Promise<void>;
}

const AppContext = createContext<AppContextValue | null>(null);

export function AppProvider({ children }: { children: ReactNode }) {
  const theme = useTheme();
  const [ready, setReady] = useState(false);
  const [authRequired, setAuthRequired] = useState(false);
  const [startupError, setStartupError] = useState<string | null>(null);
  const [engineOnline, setEngineOnline] = useState(false);
  const [engineVersion, setEngineVersion] = useState("0.10.0");
  const [coreLoaded, setCoreLoaded] = useState(false);
  const [metadata, setMetadata] = useState<CoreMetadata>(getMetadata());
  const [catalogs, setCatalogs] = useState<CoreCatalogs | null>(null);

  const [view, setView] = useState<ViewId>("profiles");
  const [settingsTab, setSettingsTab] = useState<SettingsTabId>("overview");
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);

  const [config, setConfig] = useState<AppConfig>({ folders: ["Default"] });
  const [profiles, setProfiles] = useState<Array<ProfileRecord>>([]);
  const [proxies, setProxies] = useState<Array<ProxyRecord>>([]);
  const [extensions, setExtensions] = useState<Array<ExtensionRecord>>([]);
  const [trash, setTrash] = useState<Array<TrashRecord>>([]);
  const [ownedPages, setOwnedPages] = useState<Record<string, Array<OwnedPageRecord>>>({});
  const [ownedPageStatus, setOwnedPageStatus] = useState<Record<string, string>>({});
  const [loadingPagesFor, setLoadingPagesFor] = useState<string | null>(null);
  const [defaultProfile, setDefaultProfile] =
    useState<DefaultProfileSettings>(DEFAULT_PROFILE_SETTINGS);

  const [activeFolder, setActiveFolder] = useState("All profiles");
  const [columns, setColumnsState] = useState<Array<string>>(DEFAULT_COLUMNS);
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());

  const [drawerProfileId, setDrawerProfileId] = useState<string | null>(null);
  const [editorDraft, setEditorDraft] = useState<ProfileRecord | null>(null);

  const [commandOpen, setCommandOpen] = useState(false);
  const [columnModalOpen, setColumnModalOpen] = useState(false);
  const [importModalOpen, setImportModalOpen] = useState(false);
  const [confirmState, setConfirmState] = useState<ConfirmState | null>(null);

  const [toasts, setToasts] = useState<Array<ToastItem>>([]);
  const toastSeq = useRef(1);
  const toastTimers = useRef(new Map<number, number>());
  const toastActive = useRef(true);

  const clearToastTimer = useCallback((id: number) => {
    const timer = toastTimers.current.get(id);
    if (timer !== undefined) {
      window.clearTimeout(timer);
      toastTimers.current.delete(id);
    }
  }, []);

  useEffect(() => {
    // Strict Mode may replay setup after cleaning up every pending toast.
    if (!toastActive.current) {
      toastActive.current = true;
      setToasts([]);
    }
    const timers = toastTimers.current;
    return () => {
      toastActive.current = false;
      for (const timer of timers.values()) {
        window.clearTimeout(timer);
      }
      timers.clear();
    };
  }, []);

  const notify = useCallback(
    (text: string, error = false, undo?: () => void) => {
      if (!toastActive.current) {
        return;
      }
      const id = toastSeq.current++;
      if (toastTimers.current.size >= 5) {
        const oldest = toastTimers.current.keys().next().value;
        if (oldest !== undefined) {
          clearToastTimer(oldest);
        }
      }
      setToasts((prev) => [...prev.slice(-4), { id, text, error, undo }]);
      const timer = window.setTimeout(
        () => {
          if (toastTimers.current.delete(id) && toastActive.current) {
            setToasts((prev) => prev.filter((t) => t.id !== id));
          }
        },
        undo ? 7000 : error ? 6000 : 3500,
      );
      toastTimers.current.set(id, timer);
    },
    [clearToastTimer],
  );

  const dismissToast = useCallback(
    (id: number) => {
      if (!toastActive.current) {
        return;
      }
      clearToastTimer(id);
      setToasts((prev) => prev.filter((t) => t.id !== id));
    },
    [clearToastTimer],
  );

  useEffect(() => {
    const handler = (message: string) => {
      setStartupError(String(message));
      setReady(true);
    };
    window.numeraError = handler;
    return () => {
      if (window.numeraError === handler) {
        delete window.numeraError;
      }
    };
  }, []);

  useEffect(() => {
    const raf = window.requestAnimationFrame(() => {
      try {
        const savedCols = window.localStorage.getItem(COLUMNS_KEY);
        if (savedCols) {
          const parsed = JSON.parse(savedCols) as Array<string>;
          if (Array.isArray(parsed) && parsed.length > 0) {
            setColumnsState(parsed);
          }
        }
        if (window.localStorage.getItem(SIDEBAR_KEY) === "1") {
          setSidebarCollapsed(true);
        }
      } catch {
        // ignore storage errors
      }
    });
    return () => window.cancelAnimationFrame(raf);
  }, []);

  const setColumns = useCallback((cols: Array<string>) => {
    setColumnsState(cols);
    try {
      window.localStorage.setItem(COLUMNS_KEY, JSON.stringify(cols));
    } catch {
      // ignore
    }
  }, []);

  const toggleSidebar = useCallback(() => {
    setSidebarCollapsed((prev) => {
      const next = !prev;
      try {
        window.localStorage.setItem(SIDEBAR_KEY, next ? "1" : "0");
      } catch {
        // ignore
      }
      return next;
    });
  }, []);

  const refreshProfiles = useCallback(async () => {
    const data = await api.listProfiles();
    setProfiles(Array.isArray(data) ? data : []);
  }, []);

  const refreshProxies = useCallback(async () => {
    try {
      const data = await api.listProxies();
      setProxies(Array.isArray(data) ? data : []);
    } catch {
      // optional route
    }
  }, []);

  const refreshTrash = useCallback(async () => {
    try {
      const data = await api.listTrash();
      if (Array.isArray(data)) {
        setTrash(data);
      } else if (data && Array.isArray(data.profiles)) {
        setTrash(data.profiles);
      } else {
        setTrash([]);
      }
    } catch {
      // optional route
    }
  }, []);

  const refreshExtensions = useCallback(async () => {
    try {
      const data = await api.listExtensions();
      if (Array.isArray(data)) {
        setExtensions(data);
      } else if (data && Array.isArray(data.extensions)) {
        setExtensions(data.extensions);
      } else if (data && Array.isArray(data.items)) {
        setExtensions(data.items);
      } else {
        setExtensions([]);
      }
    } catch {
      // optional route
    }
  }, []);

  const loadOwnedPages = useCallback(async (profileId: string) => {
    if (!profileId) {
      return;
    }
    setLoadingPagesFor(profileId);
    setOwnedPageStatus((prev) => ({ ...prev, [profileId]: "" }));
    try {
      const res = await api.listProfilePages(profileId);
      const list = Array.isArray(res.pages) ? res.pages : [];
      setOwnedPages((prev) => ({ ...prev, [profileId]: list }));
      setOwnedPageStatus((prev) => ({
        ...prev,
        [profileId]: list.length === 0 ? "No eligible pages found." : "",
      }));
    } catch (error) {
      setOwnedPageStatus((prev) => ({
        ...prev,
        [profileId]: errorMessage(error, "Could not load open pages."),
      }));
    } finally {
      setLoadingPagesFor((cur) => (cur === profileId ? null : cur));
    }
  }, []);

  const refreshAll = useCallback(async () => {
    setStartupError(null);
    setAuthRequired(false);
    try {
      const health = await api.getHealth();
      if (typeof health.version === "string") {
        setEngineVersion(health.version);
      }
      const [cfg, profs, prox, exts, tr] = await Promise.allSettled([
        api.getConfig(),
        api.listProfiles(),
        api.listProxies(),
        api.listExtensions(),
        api.listTrash(),
      ]);
      if (
        (cfg.status === "rejected" &&
          cfg.reason instanceof ApiError &&
          cfg.reason.status === 401) ||
        (profs.status === "rejected" &&
          profs.reason instanceof ApiError &&
          profs.reason.status === 401)
      ) {
        setEngineOnline(false);
        setAuthRequired(true);
        return;
      }
      setAuthRequired(false);
      setEngineOnline(true);
      if (cfg.status === "fulfilled") {
        setConfig(cfg.value);
        if (typeof cfg.value.version === "string") {
          setEngineVersion(cfg.value.version);
        }
      }
      if (profs.status === "fulfilled" && Array.isArray(profs.value)) {
        setProfiles(profs.value);
      }
      if (prox.status === "fulfilled" && Array.isArray(prox.value)) {
        setProxies(prox.value);
      }
      if (exts.status === "fulfilled") {
        const val = exts.value;
        if (Array.isArray(val)) {
          setExtensions(val);
        } else if (val && Array.isArray(val.extensions)) {
          setExtensions(val.extensions);
        } else if (val && Array.isArray(val.items)) {
          setExtensions(val.items);
        }
      }
      if (tr.status === "fulfilled") {
        const val = tr.value;
        if (Array.isArray(val)) {
          setTrash(val);
        } else if (val && Array.isArray(val.profiles)) {
          setTrash(val.profiles);
        }
      }
    } catch (error) {
      setEngineOnline(false);
      if (error instanceof ApiError && error.status === 401) {
        setAuthRequired(true);
      } else {
        setStartupError(errorMessage(error, "Could not reach the local engine."));
      }
    } finally {
      setReady(true);
    }
  }, []);

  useEffect(() => {
    let active = true;
    void (async () => {
      const mod = await loadCore();
      if (active && mod) {
        setCoreLoaded(true);
        setMetadata(getMetadata());
        const { getCatalogs } = await import("@/core");
        setCatalogs(getCatalogs());
      }
    })();
    const timer = window.setTimeout(() => {
      if (active) {
        void refreshAll();
      }
    }, 0);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [refreshAll]);

  // Global keyboard shortcuts (Ctrl/Cmd+K command palette, Escape close overlays)
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommandOpen((o) => !o);
      } else if (e.key === "Escape") {
        if (commandOpen) {
          setCommandOpen(false);
        } else if (drawerProfileId) {
          setDrawerProfileId(null);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [commandOpen, drawerProfileId]);

  const toggleSelect = useCallback((id: string) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  }, []);

  const selectAll = useCallback((ids: Array<string>) => {
    setSelectedIds(new Set(ids));
  }, []);

  const clearSelection = useCallback(() => setSelectedIds(new Set()), []);

  const openNewProfile = useCallback(() => {
    const folder =
      activeFolder === "All profiles" ? (config.folders?.[0] ?? "Default") : activeFolder;
    const engine = config.default_engine ?? "cloak";
    const base = makeLocalProfile(folder, engine);
    base._new = true;
    base.name = `profile ${profiles.length + 1}`;
    base.osPreset = defaultProfile.osPreset;
    base.browserVersion = defaultProfile.browserVersion;
    base.screen = defaultProfile.screen;
    setDrawerProfileId(null);
    setEditorDraft(base);
  }, [activeFolder, config.default_engine, config.folders, defaultProfile, profiles.length]);

  const openEditProfile = useCallback((p: ProfileRecord) => {
    setDrawerProfileId(null);
    setEditorDraft({ ...p, _new: false });
  }, []);

  const closeEditor = useCallback(() => setEditorDraft(null), []);

  const createMultipleProfiles = useCallback(
    async (count: number) => {
      const safe = Math.max(1, Math.min(50, Math.round(count)));
      const folder =
        activeFolder === "All profiles" ? (config.folders?.[0] ?? "Default") : activeFolder;
      const engine = config.default_engine ?? "cloak";
      try {
        for (let i = 0; i < safe; i++) {
          const p = makeLocalProfile(folder, engine);
          p.name = `profile ${profiles.length + i + 1}`;
          await api.createProfile(p);
        }
        await refreshProfiles();
        notify(`Created ${safe} profile${safe === 1 ? "" : "s"}.`);
      } catch (error) {
        notify(errorMessage(error, "Could not create profiles."), true);
      }
    },
    [activeFolder, config.default_engine, config.folders, notify, profiles.length, refreshProfiles],
  );

  const saveEditorProfile = useCallback(
    async (draft: ProfileRecord) => {
      try {
        if (draft._new) {
          const { _new: _omit, _rev: _r, ...payload } = draft;
          await api.createProfile(payload);
          notify(`Profile "${draft.name}" created.`);
        } else {
          const { _new: _omit, ...payload } = draft;
          await api.updateProfile(draft.id, payload);
          notify(`Profile "${draft.name}" saved.`);
        }
        setEditorDraft(null);
        await refreshProfiles();
      } catch (error) {
        notify(errorMessage(error, "Could not save profile."), true);
      }
    },
    [notify, refreshProfiles],
  );

  const updateProfileField = useCallback(
    async (id: string, patch: Partial<ProfileRecord>, msg?: string) => {
      try {
        await api.updateProfile(id, patch);
        await refreshProfiles();
        if (msg) {
          notify(msg);
        }
      } catch (error) {
        notify(errorMessage(error, "Could not update profile."), true);
      }
    },
    [notify, refreshProfiles],
  );

  const launchProfile = useCallback(
    async (id: string) => {
      try {
        await api.launchProfile(id);
        await refreshProfiles();
        notify("Profile started.");
      } catch (error) {
        notify(errorMessage(error, "Could not start profile."), true);
      }
    },
    [notify, refreshProfiles],
  );

  const stopProfile = useCallback(
    async (id: string) => {
      try {
        await api.stopProfile(id);
        await refreshProfiles();
        notify("Profile stopped.");
      } catch (error) {
        notify(errorMessage(error, "Could not stop profile."), true);
      }
    },
    [notify, refreshProfiles],
  );

  const deleteProfile = useCallback(
    async (id: string) => {
      try {
        await api.deleteProfile(id, false);
        if (drawerProfileId === id) {
          setDrawerProfileId(null);
        }
        setSelectedIds((prev) => {
          const n = new Set(prev);
          n.delete(id);
          return n;
        });
        await Promise.all([refreshProfiles(), refreshTrash()]);
        notify("Profile moved to Trash.", false, async () => {
          try {
            await api.restoreTrash(id);
            await Promise.all([refreshProfiles(), refreshTrash()]);
            notify("Profile restored.");
          } catch {
            notify("Could not restore profile.", true);
          }
        });
      } catch (error) {
        notify(errorMessage(error, "Could not delete profile."), true);
      }
    },
    [drawerProfileId, notify, refreshProfiles, refreshTrash],
  );

  const cloneProfile = useCallback(
    async (id: string) => {
      try {
        const src = profiles.find((p) => p.id === id);
        if (!src) {
          return;
        }
        const { id: _id, _new: _n, _rev: _r, ...rest } = src;
        await api.createProfile({ ...rest, name: `${src.name} copy` });
        await refreshProfiles();
        notify("Profile cloned.");
      } catch (error) {
        notify(errorMessage(error, "Could not clone profile."), true);
      }
    },
    [notify, profiles, refreshProfiles],
  );

  const value: AppContextValue = {
    ready,
    authRequired,
    startupError,
    engineOnline,
    engineVersion,
    coreLoaded,
    metadata,
    catalogs,
    view,
    setView: (v) => {
      setEditorDraft(null);
      setView(v);
    },
    settingsTab,
    setSettingsTab,
    sidebarCollapsed,
    toggleSidebar,
    themePref: theme.pref,
    resolvedTheme: theme.resolved,
    setThemePref: theme.setPref,
    toggleTheme: theme.toggle,
    config,
    profiles,
    proxies,
    extensions,
    trash,
    defaultProfile,
    setDefaultProfile,
    activeFolder,
    setActiveFolder,
    columns,
    setColumns,
    selectedIds,
    toggleSelect,
    selectAll,
    clearSelection,
    drawerProfileId,
    setDrawerProfileId,
    editorDraft,
    openNewProfile,
    openEditProfile,
    closeEditor,
    setEditorDraft,
    commandOpen,
    setCommandOpen,
    columnModalOpen,
    setColumnModalOpen,
    importModalOpen,
    setImportModalOpen,
    confirmState,
    askConfirm: setConfirmState,
    closeConfirm: () => setConfirmState(null),
    toasts,
    notify,
    dismissToast,
    refreshAll,
    refreshProfiles,
    refreshProxies,
    refreshTrash,
    refreshExtensions,
    ownedPages,
    ownedPageStatus,
    loadingPagesFor,
    loadOwnedPages,
    createMultipleProfiles,
    saveEditorProfile,
    updateProfileField,
    launchProfile,
    stopProfile,
    deleteProfile,
    cloneProfile,
  };

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
}

export function useApp(): AppContextValue {
  const ctx = useContext(AppContext);
  if (!ctx) {
    throw new Error("useApp must be used inside AppProvider");
  }
  return ctx;
}
