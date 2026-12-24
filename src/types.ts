export type EqCategory =
  | "all"
  | "custom"
  | "fps"
  | "games"
  | "movies_voice"
  | "music"
  | "hyperx";

export interface EqPreset {
  id: string;
  name: string;
  category: EqCategory;
  gains: number[];
  is_built_in: boolean;
}

export type ConnectionStatus =
  | "disconnected"
  | "permission_denied"
  | "connecting"
  | "dongle_only"
  | "connected"
  | "demo";

export type ChargingState = "not_charging" | "charging" | "full" | "unknown";
export type EqSyncStatus = "local_saved" | "applied" | "modified";

export interface DriverCapabilities {
  has_eq_10band: boolean;
  has_eq_slot: boolean;
  eq_slot_range: [number, number] | null;
  has_battery: boolean;
  has_charging: boolean;
  has_mic_mute: boolean;
  has_sidetone: boolean;
  has_sidetone_level: boolean;
  sidetone_level_range: [number, number] | null;
  has_voice_prompts: boolean;
  has_auto_off: boolean;
  has_playback_mute: boolean;
  has_chatmix: boolean;
  has_color: boolean;
  has_mic_boom: boolean;
  rated_hours_24g: number;
  rated_hours_bt: number | null;
  rated_charge_minutes: number;
}

export interface BatteryEstimate {
  percent: number;
  hours_24g: number;
  hours_bt: number | null;
  minutes_to_full: number | null;
  charging_state: ChargingState;
}

export interface DiscoveredDevice {
  id: string;
  model_key: string;
  name: string;
  vid: number;
  pid: number;
  path: string;
  is_demo: boolean;
}

export interface PacketLogEntry {
  timestamp_ms: number;
  direction: string;
  summary: string;
  hex: string;
}

export interface HeadsetState {
  connection_status: ConnectionStatus;
  telemetry_blocked: boolean;
  active_device: DiscoveredDevice | null;
  capabilities: DriverCapabilities;
  discovered_devices: DiscoveredDevice[];
  battery_percent: number | null;
  charging_state: ChargingState;
  battery_estimate: BatteryEstimate | null;
  battery_voltage_mv: number | null;
  sku_color: string | null;
  mic_muted: boolean | null;
  sidetone_enabled: boolean | null;
  sidetone_level: number | null;
  voice_prompts_enabled: boolean | null;
  playback_muted: boolean | null;
  auto_off_seconds: number | null;
  eq_slot: number | null;
  chatmix: number | null;
  mic_boom_raw: number | null;
  raw_info_hex: string | null;
  eq_gains: number[];
  active_preset_id: string | null;
  eq_sync_status: EqSyncStatus;
  eq_live_apply: boolean;
  eq_extended_range: boolean;
  custom_presets: EqPreset[];
  language: string;
  minimize_to_tray: boolean;
  auto_poll: boolean;
  last_error: string | null;
}

export interface LinuxDiagnostics {
  kernel_version: string;
  kernel_supports_cloud3s_quirk: boolean;
  udev_rules_installed: boolean;
  active_quirks: string;
  cloud3s_quirk_active: boolean;
  recommended_quirk_token: string;
  udev_install_command: string;
  runtime_quirk_command: string;
  permanent_kernel_param: string;
}

export const EQ_BANDS_HZ = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

export function formatHours(hours: number): string {
  const safe = Math.max(0, hours);
  if (safe >= 10) return `${Math.round(safe)}h`;
  const mins = Math.round(safe * 60);
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h === 0) return `${m}m`;
  if (m === 0) return `${h}h`;
  return `${h}h ${m}m`;
}
