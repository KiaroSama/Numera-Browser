//! Shared typed capability inventory across CLI, HTTP/OpenAPI, MCP, and Dashboard.

use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ParityEntry {
    pub id: &'static str,
    pub cli_command: &'static str,
    pub http_route: &'static str,
    pub mcp_tool: &'static str,
    pub dashboard_surface: &'static str,
}

const VALID_METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];

pub const PARITY_INVENTORY: &[ParityEntry] = &[
    // Core workspace & v0.50.0 capabilities
    ParityEntry {
        id: "app-ready",
        cli_command: "ready",
        http_route: "GET /api/ready",
        mcp_tool: "app_ready",
        dashboard_surface: "health",
    },
    ParityEntry {
        id: "profiles-list",
        cli_command: "list",
        http_route: "GET /api/profiles",
        mcp_tool: "list_profiles",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-create",
        cli_command: "create",
        http_route: "POST /api/profiles",
        mcp_tool: "create_profile",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-update",
        cli_command: "edit",
        http_route: "PUT /api/profiles/{id}",
        mcp_tool: "update_profile",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-delete",
        cli_command: "delete",
        http_route: "DELETE /api/profiles/{id}",
        mcp_tool: "delete_profile",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-launch",
        cli_command: "launch",
        http_route: "POST /api/profiles/{id}/launch",
        mcp_tool: "launch_profile",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-stop",
        cli_command: "stop",
        http_route: "POST /api/profiles/{id}/stop",
        mcp_tool: "stop_profile",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-health",
        cli_command: "check",
        http_route: "GET /api/profiles/health",
        mcp_tool: "profile_health",
        dashboard_surface: "health",
    },
    ParityEntry {
        id: "profile-collisions",
        cli_command: "collisions",
        http_route: "GET /api/profiles/collisions",
        mcp_tool: "profile_collisions",
        dashboard_surface: "health",
    },
    ParityEntry {
        id: "profile-capabilities",
        cli_command: "capabilities",
        http_route: "GET /api/profiles/{id}/capabilities",
        mcp_tool: "profile_capabilities",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-effective-identity",
        cli_command: "effective-identity",
        http_route: "GET /api/profiles/{id}/effective-identity",
        mcp_tool: "profile_effective_identity",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "profile-cookies-export",
        cli_command: "cookies export",
        http_route: "GET /api/profiles/{id}/cookies/export",
        mcp_tool: "cookies_export",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "audit-fingerprint",
        cli_command: "audit-fingerprint",
        http_route: "POST /api/profiles/{id}/audit",
        mcp_tool: "audit_fingerprint",
        dashboard_surface: "profile-audit",
    },
    ParityEntry {
        id: "trash-list",
        cli_command: "trash list",
        http_route: "GET /api/profiles/trash",
        mcp_tool: "trash_list",
        dashboard_surface: "trash",
    },
    ParityEntry {
        id: "trash-restore",
        cli_command: "trash restore",
        http_route: "POST /api/profiles/{id}/restore",
        mcp_tool: "trash_restore",
        dashboard_surface: "trash",
    },
    ParityEntry {
        id: "trash-purge",
        cli_command: "trash purge",
        http_route: "DELETE /api/profiles/trash/{id}",
        mcp_tool: "trash_purge",
        dashboard_surface: "trash",
    },
    ParityEntry {
        id: "trash-empty",
        cli_command: "trash empty",
        http_route: "POST /api/profiles/trash/empty",
        mcp_tool: "trash_empty",
        dashboard_surface: "trash",
    },
    ParityEntry {
        id: "workspace-search",
        cli_command: "search",
        http_route: "GET /api/search",
        mcp_tool: "search",
        dashboard_surface: "command-palette",
    },
    ParityEntry {
        id: "cache-status",
        cli_command: "cache status",
        http_route: "GET /api/storage/caches",
        mcp_tool: "cache_status",
        dashboard_surface: "settings-storage",
    },
    ParityEntry {
        id: "cache-clean",
        cli_command: "cache clean",
        http_route: "POST /api/storage/caches/clean",
        mcp_tool: "cache_clean",
        dashboard_surface: "settings-storage",
    },
    ParityEntry {
        id: "proxies-list",
        cli_command: "proxy list",
        http_route: "GET /api/proxies",
        mcp_tool: "list_proxies",
        dashboard_surface: "proxies",
    },
    ParityEntry {
        id: "proxy-test",
        cli_command: "proxy test",
        http_route: "POST /api/proxies/{id}/test",
        mcp_tool: "proxy_test",
        dashboard_surface: "proxies",
    },
    ParityEntry {
        id: "proxy-assign",
        cli_command: "proxy assign",
        http_route: "POST /api/proxies/assign",
        mcp_tool: "proxy_assign",
        dashboard_surface: "proxies",
    },
    ParityEntry {
        id: "fleet-start",
        cli_command: "fleet start",
        http_route: "POST /api/fleet/start",
        mcp_tool: "fleet_start",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "fleet-stop",
        cli_command: "fleet stop",
        http_route: "POST /api/fleet/stop",
        mcp_tool: "fleet_stop",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "fleet-sync",
        cli_command: "fleet sync",
        http_route: "POST /api/fleet/sync",
        mcp_tool: "fleet_sync",
        dashboard_surface: "profiles",
    },
    ParityEntry {
        id: "workflow-list",
        cli_command: "workflow list",
        http_route: "GET /api/workflows",
        mcp_tool: "workflow_list",
        dashboard_surface: "workflows",
    },
    ParityEntry {
        id: "workflow-save",
        cli_command: "workflow save",
        http_route: "POST /api/workflows",
        mcp_tool: "workflow_save",
        dashboard_surface: "workflows",
    },
    ParityEntry {
        id: "workflow-run",
        cli_command: "workflow run",
        http_route: "POST /api/workflows/{id}/run",
        mcp_tool: "workflow_run",
        dashboard_surface: "workflows",
    },
    ParityEntry {
        id: "workflow-cancel",
        cli_command: "workflow cancel",
        http_route: "POST /api/workflows/runs/{run_id}/cancel",
        mcp_tool: "workflow_cancel",
        dashboard_surface: "workflows",
    },
    ParityEntry {
        id: "scrapling-status",
        cli_command: "scrapling status",
        http_route: "GET /api/integrations/scrapling/status",
        mcp_tool: "scrapling_status",
        dashboard_surface: "scrapling",
    },
    ParityEntry {
        id: "scrapling-extract",
        cli_command: "scrapling extract",
        http_route: "POST /api/integrations/scrapling/extract",
        mcp_tool: "scrapling_extract",
        dashboard_surface: "scrapling",
    },
    ParityEntry {
        id: "scrapling-update-check",
        cli_command: "scrapling update check",
        http_route: "POST /api/integrations/scrapling/updates/check",
        mcp_tool: "scrapling_update_check",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "scrapling-update-apply",
        cli_command: "scrapling update apply",
        http_route: "POST /api/integrations/scrapling/updates/apply",
        mcp_tool: "scrapling_update_apply",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "scrapling-update-config",
        cli_command: "scrapling update config",
        http_route: "PUT /api/integrations/scrapling/updates/config",
        mcp_tool: "scrapling_update_config",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "provider-core-v2",
        cli_command: "core status",
        http_route: "GET /api/providers/numera-core-v2",
        mcp_tool: "engine_providers",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "updates-check",
        cli_command: "update check",
        http_route: "GET /api/updates/check",
        mcp_tool: "update_check",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "updates-apply",
        cli_command: "update apply",
        http_route: "POST /api/updates/apply",
        mcp_tool: "update_apply",
        dashboard_surface: "settings",
    },
    ParityEntry {
        id: "support-donate",
        cli_command: "support",
        http_route: "GET /api/support",
        mcp_tool: "get_support_info",
        dashboard_surface: "help-donate",
    },
];

pub fn find_by_id(id: &str) -> Option<&'static ParityEntry> {
    PARITY_INVENTORY.iter().find(|entry| entry.id == id)
}

fn valid_http_route(route: &str) -> bool {
    let mut parts = route.split(' ');
    let (Some(method), Some(path), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if !VALID_METHODS.contains(&method) {
        return false;
    }
    if !path.starts_with("/api/") || path.len() <= 5 {
        return false;
    }
    !path.chars().any(char::is_whitespace)
}

pub fn validate_entries(entries: &[ParityEntry]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    let mut clis = BTreeSet::new();
    let mut routes = BTreeSet::new();
    let mut mcps = BTreeSet::new();

    for entry in entries {
        if entry.id.trim().is_empty() {
            errors.push("parity entry has empty id".into());
        } else if !ids.insert(entry.id) {
            errors.push(format!("duplicate parity id: '{}'", entry.id));
        }

        if entry.cli_command.trim().is_empty() {
            errors.push(format!("entry '{}' has empty cli_command", entry.id));
        } else if !clis.insert(entry.cli_command) {
            errors.push(format!("duplicate cli_command: '{}'", entry.cli_command));
        }

        if !valid_http_route(entry.http_route) {
            errors.push(format!(
                "entry '{}' has invalid http_route '{}' (expected 'METHOD /api/...')",
                entry.id, entry.http_route
            ));
        } else if !routes.insert(entry.http_route) {
            errors.push(format!("duplicate http_route: '{}'", entry.http_route));
        }

        if entry.mcp_tool.trim().is_empty() {
            errors.push(format!("entry '{}' has empty mcp_tool", entry.id));
        } else if !mcps.insert(entry.mcp_tool) {
            errors.push(format!("duplicate mcp_tool: '{}'", entry.mcp_tool));
        }

        if entry.dashboard_surface.trim().is_empty() {
            errors.push(format!("entry '{}' has empty dashboard_surface", entry.id));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn validate_inventory() -> Result<(), Vec<String>> {
    validate_entries(PARITY_INVENTORY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_inventory_is_valid() {
        assert_eq!(validate_inventory(), Ok(()));
    }

    #[test]
    fn required_v050_capabilities_are_registered() {
        for id in [
            "scrapling-status",
            "scrapling-extract",
            "audit-fingerprint",
            "profile-delete",
            "trash-list",
            "trash-restore",
            "trash-purge",
            "trash-empty",
            "workspace-search",
            "cache-status",
            "cache-clean",
            "support-donate",
            "profiles-list",
            "proxies-list",
        ] {
            assert!(find_by_id(id).is_some(), "missing required parity id {id}");
        }
    }

    #[test]
    fn validator_catches_duplicates_and_bad_routes() {
        let bad = [
            ParityEntry {
                id: "dup",
                cli_command: "a",
                http_route: "BAD /v1/x",
                mcp_tool: "tool_a",
                dashboard_surface: "surf",
            },
            ParityEntry {
                id: "dup",
                cli_command: "a",
                http_route: "GET /api/x",
                mcp_tool: "tool_a",
                dashboard_surface: "",
            },
        ];
        let errs = validate_entries(&bad).err().unwrap_or_default();
        assert!(errs.iter().any(|e| e.contains("duplicate parity id")));
        assert!(errs.iter().any(|e| e.contains("duplicate cli_command")));
        assert!(errs.iter().any(|e| e.contains("duplicate mcp_tool")));
        assert!(errs.iter().any(|e| e.contains("invalid http_route")));
        assert!(errs.iter().any(|e| e.contains("empty dashboard_surface")));
    }
}
