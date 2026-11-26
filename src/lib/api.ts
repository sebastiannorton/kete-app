import { invoke } from "@tauri-apps/api/core";
import type { Mode, Settings, Tooltip } from "../../packages/shared-types/src/index";

export function getSettings(): Promise<Settings> {
  return invoke("get_settings");
}

export function setSetting(key: string, value: string): Promise<void> {
  return invoke("set_setting", { key, value });
}

export function setMode(mode: Mode): Promise<void> {
  return invoke("set_mode", { mode });
}

export function getTooltips(): Promise<Tooltip[]> {
  return invoke("get_tooltips");
}
