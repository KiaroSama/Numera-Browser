"use client";

import { useCallback, useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { api } from "@/api/endpoints";
import { Button, Input, Select } from "@/components/ui/primitives";
import type { ScheduleRecord } from "@/core/api-types";
import { useApp } from "@/lib/store";
import { errorMessage } from "@/lib/utils";

export function AutomationView() {
  const { profiles, notify } = useApp();
  const [schedules, setSchedules] = useState<Array<ScheduleRecord>>([]);
  const [profileId, setProfileId] = useState("");
  const [everyHours, setEveryHours] = useState(12);
  const [minutes, setMinutes] = useState(5);

  const load = useCallback(async () => {
    try {
      const list = await api.listSchedules();
      setSchedules(Array.isArray(list) ? list : []);
    } catch {
      setSchedules([]);
    }
  }, []);

  useEffect(() => {
    let active = true;
    api
      .listSchedules()
      .then((list) => {
        if (active) {
          setSchedules(Array.isArray(list) ? list : []);
        }
      })
      .catch(() => {
        if (active) {
          setSchedules([]);
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const selectedProfileId = profileId || profiles[0]?.id || "";

  const create = async () => {
    if (!selectedProfileId) {
      return;
    }
    try {
      await api.createSchedule({
        profileId: selectedProfileId,
        everyHours,
        minutes,
        preset: "default",
      });
      await load();
      notify("Schedule created.");
    } catch (error) {
      notify(errorMessage(error, "Could not create schedule."), true);
    }
  };

  const remove = async (id: string) => {
    try {
      await api.deleteSchedule(id);
      await load();
      notify("Schedule deleted.");
    } catch (error) {
      notify(errorMessage(error, "Could not delete schedule."), true);
    }
  };

  return (
    <div className="flex-1 overflow-y-auto bg-canvas px-8 py-6">
      <div className="max-w-[780px] space-y-6">
        <div>
          <h1 className="text-[20px] font-normal text-ink">Automation</h1>
          <p className="mt-1 text-[13px] text-ink-2">
            Schedule recurring profile warm-up sessions.
          </p>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-[1fr_110px_110px_auto] gap-2.5 items-end">
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Profile</label>
            <Select value={selectedProfileId} onChange={(e) => setProfileId(e.target.value)}>
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </Select>
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Every (h)</label>
            <Input
              type="number"
              min={1}
              value={everyHours}
              onChange={(e) => setEveryHours(Number(e.target.value) || 1)}
            />
          </div>
          <div className="space-y-1">
            <label className="text-[12px] text-ink-2">Duration (m)</label>
            <Input
              type="number"
              min={1}
              value={minutes}
              onChange={(e) => setMinutes(Number(e.target.value) || 1)}
            />
          </div>
          <Button variant="primary" disabled={!selectedProfileId} onClick={() => void create()}>
            <Plus className="h-4 w-4" />
            Add schedule
          </Button>
        </div>

        <div className="divide-y divide-line-subtle border-t border-line-subtle">
          {schedules.length === 0 ? (
            <p className="py-10 text-center text-[13px] text-ink-muted">No schedules yet.</p>
          ) : (
            schedules.map((sch) => {
              const id = String(sch.id ?? "");
              return (
                <div key={id} className="flex items-center justify-between py-3 text-[13px]">
                  <div>
                    <div className="text-ink">{String(sch.profileId ?? id)}</div>
                    <div className="text-[12px] text-ink-muted tabular-nums">
                      Every {String(sch.everyHours ?? "?")}h · {String(sch.minutes ?? "?")}m warm-up
                    </div>
                  </div>
                  <Button variant="ghost" size="sm" onClick={() => void remove(id)}>
                    <Trash2 className="h-3.5 w-3.5 text-danger" />
                    Delete
                  </Button>
                </div>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
