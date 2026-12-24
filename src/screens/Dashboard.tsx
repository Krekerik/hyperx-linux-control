import { useState } from "react";
import { EqCurveSvg } from "../components/EqCurveSvg";
import { tr } from "../i18n";
import { EqPreset, formatHours, HeadsetState, LinuxDiagnostics } from "../types";

interface DashboardProps {
  state: HeadsetState;
  builtins: EqPreset[];
  diag: LinuxDiagnostics | null;
  onStartDemo: () => void;
  onDisconnect: () => void;
  onRefresh: () => void;
  onOpenEqualizer: () => void;
  onInstallUdev: () => void;
  onApplyQuirk: () => void;
  onMicMute: (v: boolean) => void;
  onSidetone: (v: boolean) => void;
  onVoicePrompts: (v: boolean) => void;
  onAutoOff: (sec: number) => void;
}

export function Dashboard({
  state,
  builtins,
  diag,
  onStartDemo,
  onDisconnect,
  onRefresh,
  onOpenEqualizer,
  onInstallUdev,
  onApplyQuirk,
  onMicMute,
  onSidetone,
  onVoicePrompts,
  onAutoOff,
}: DashboardProps) {
  const t = tr(state.language);
  const [showCustom, setShowCustom] = useState(false);
  const [customMins, setCustomMins] = useState("45");

  const isLive =
    state.connection_status === "connected" || state.connection_status === "demo";
  const caps = state.capabilities;

  const needsUdev = diag && !diag.udev_rules_installed;
  const needsQuirk =
    diag &&
    diag.kernel_supports_cloud3s_quirk &&
    !diag.cloud3s_quirk_active &&
    (state.active_device?.model_key === "cloud3s" ||
      state.discovered_devices.some((d) => d.model_key === "cloud3s"));

  const pct = state.battery_percent;
  const est = state.battery_estimate;
  const barColor =
    pct == null
      ? "var(--muted)"
      : pct <= 15
      ? "var(--danger)"
      : pct <= 35
      ? "var(--amber)"
      : "var(--green)";

  const chargeLabel = state.telemetry_blocked
    ? t.writeOnly
    : state.charging_state === "charging"
    ? t.charging
    : state.charging_state === "full"
    ? t.fullyCharged
    : state.charging_state === "not_charging"
    ? t.discharging
    : t.unknown;

  const activePresetName =
    builtins.find((p) => p.id === state.active_preset_id)?.name ??
    state.custom_presets.find((p) => p.id === state.active_preset_id)?.name ??
    t.eqCustom;

  const syncLabel =
    state.eq_sync_status === "applied"
      ? t.eqApplied
      : state.eq_sync_status === "modified"
      ? t.eqModified
      : t.eqLocal;

  const autoPresets = [
    { sec: 0, label: t.never },
    { sec: 600, label: "10m" },
    { sec: 1200, label: "20m" },
    { sec: 1800, label: "30m" },
  ];

  return (
    <>
      {(needsUdev || needsQuirk) && (
        <div className="card amber-border">
          <div className="card-title">{t.linuxSetup}</div>
          <div className="muted">
            {needsUdev && `${t.udevStatus}: ${t.missing}. `}
            {needsQuirk && `${t.quirkStatus}: ${t.missing} (${diag?.recommended_quirk_token}).`}
          </div>
          <div className="row">
            {needsUdev && (
              <button className="btn primary sm" onClick={onInstallUdev}>
                {t.installUdev} (pkexec)
              </button>
            )}
            {needsQuirk && (
              <button className="btn primary sm" onClick={onApplyQuirk}>
                {t.applyQuirk} (pkexec)
              </button>
            )}
          </div>
          {needsQuirk && diag && (
            <div className="small">
              {t.permanentParam}: <code>{diag.permanent_kernel_param}</code>
            </div>
          )}
        </div>
      )}

      {!isLive && state.connection_status !== "dongle_only" && (
        <div className="card">
          <div className="card-title">{t.emptyTitle}</div>
          <div className="muted">{t.emptyBody}</div>
          {state.last_error && (
            <div className="small" style={{ color: "var(--danger)" }}>
              {state.last_error}
            </div>
          )}
          <div className="row">
            <button className="btn primary" onClick={onStartDemo}>
              {t.tryDemo}
            </button>
          </div>
        </div>
      )}

      {state.connection_status === "dongle_only" && (
        <div className="card amber-border">
          <div className="muted">{t.dongleOnlyHint}</div>
          <div className="row">
            <button className="btn sm" onClick={onRefresh}>
              {t.refresh}
            </button>
            <button className="btn sm" onClick={onDisconnect}>
              {t.disconnect}
            </button>
          </div>
        </div>
      )}

      <div className="two-col">
        <div className="card">
          <div className="row-between">
            <div className="card-title">{t.batteryTitle}</div>
            <span className={`pill ${state.telemetry_blocked ? "amber" : ""}`}>
              {chargeLabel}
            </span>
          </div>

          {state.telemetry_blocked && pct == null ? (
            <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
              <div className="small" style={{ color: "var(--amber)", fontWeight: 600 }}>
                {t.telemetryBlockedTitle}
              </div>
              <div className="muted">{t.telemetryBlockedBody}</div>
              <div className="row">
                <button className="btn sm" onClick={onRefresh}>
                  {t.retryRead}
                </button>
                {diag?.kernel_supports_cloud3s_quirk && !diag.cloud3s_quirk_active && (
                  <button className="btn primary sm" onClick={onApplyQuirk}>
                    {t.applyQuirk}
                  </button>
                )}
              </div>
            </div>
          ) : (
            <>
              <div className="row" style={{ alignItems: "baseline" }}>
                <div className="big-pct">{pct != null ? `${pct}%` : "—"}</div>
                {state.sku_color && <span className="muted">· {state.sku_color}</span>}
                {state.battery_voltage_mv != null && (
                  <span className="muted">· {(state.battery_voltage_mv / 1000).toFixed(2)} V</span>
                )}
              </div>
              <div className="progress-track">
                <div
                  className="progress-fill"
                  style={{ width: `${pct ?? 0}%`, background: barColor }}
                />
              </div>
              {est && (
                <div className="small">
                  {est.charging_state === "charging" && est.minutes_to_full != null
                    ? `${t.estCharge}: ~${est.minutes_to_full}m`
                    : `${t.estRemaining}: ~${formatHours(est.hours_24g)} (2.4G)${
                        est.hours_bt != null ? ` · ~${formatHours(est.hours_bt)} (BT)` : ""
                      }`}
                </div>
              )}
            </>
          )}
        </div>

        {(caps.has_eq_10band || !isLive) && (
          <div className="card">
            <div className="row-between">
              <div>
                <div className="small">{t.activeEq}</div>
                <div className="card-title">{activePresetName}</div>
              </div>
              <span className={`pill ${state.eq_sync_status === "applied" ? "green" : ""}`}>
                {syncLabel}
              </span>
            </div>
            <EqCurveSvg
              gains={state.eq_gains}
              maxRange={state.eq_extended_range ? 12 : 8}
              height={58}
              showGrid={false}
              showDots={false}
            />
            <div className="row">
              <button className="btn sm" onClick={onOpenEqualizer}>
                {t.openEqualizer} →
              </button>
            </div>
          </div>
        )}
      </div>

      {isLive && (
        <div className="card">
          <div className="row-between">
            <div className="card-title">{t.quickControls}</div>
            {state.telemetry_blocked && <span className="pill amber">{t.writeOnly}</span>}
          </div>

          {caps.has_mic_mute && (
            <div className="row-between">
              <span>{t.micMute}</span>
              <label className="switch">
                <input
                  type="checkbox"
                  checked={state.mic_muted === true}
                  onChange={(e) => onMicMute(e.target.checked)}
                />
                <span className="slider" />
              </label>
            </div>
          )}

          {caps.has_sidetone && (
            <div className="row-between">
              <span>{t.sidetone}</span>
              <label className="switch">
                <input
                  type="checkbox"
                  checked={state.sidetone_enabled === true}
                  onChange={(e) => onSidetone(e.target.checked)}
                />
                <span className="slider" />
              </label>
            </div>
          )}

          {caps.has_voice_prompts && (
            <div className="row-between">
              <span>{t.voicePrompts}</span>
              <label className="switch">
                <input
                  type="checkbox"
                  checked={state.voice_prompts_enabled === true}
                  onChange={(e) => onVoicePrompts(e.target.checked)}
                />
                <span className="slider" />
              </label>
            </div>
          )}

          {caps.has_chatmix && (
            <div className="row-between">
              <span>{t.chatmix}</span>
              <span className="pill">
                {state.chatmix != null
                  ? state.chatmix === 0
                    ? "Balanced"
                    : state.chatmix < 0
                    ? `Game ${Math.abs(state.chatmix)}`
                    : `Chat ${state.chatmix}`
                  : "—"}
              </span>
            </div>
          )}

          {caps.has_auto_off && (
            <>
              <div className="divider" />
              <div className="row-between">
                <span>{t.autoOff}</span>
                <span className="small" style={{ color: "var(--red)" }}>
                  {state.auto_off_seconds != null
                    ? state.auto_off_seconds === 0
                      ? t.never
                      : `${Math.round(state.auto_off_seconds / 60)}m`
                    : "—"}
                </span>
              </div>
              <div className="row">
                {autoPresets.map((ap) => (
                  <button
                    key={ap.sec}
                    className={`chip ${state.auto_off_seconds === ap.sec ? "selected" : ""}`}
                    onClick={() => onAutoOff(ap.sec)}
                  >
                    {ap.label}
                  </button>
                ))}
                <button className="chip" onClick={() => setShowCustom(true)}>
                  {t.custom}
                </button>
              </div>
            </>
          )}
        </div>
      )}

      {showCustom && (
        <div className="modal-backdrop" onClick={() => setShowCustom(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="card-title">{t.customAutoOff}</div>
            <input
              className="input"
              type="number"
              min={0}
              max={1092}
              value={customMins}
              onChange={(e) => setCustomMins(e.target.value)}
            />
            <div className="row" style={{ justifyContent: "flex-end" }}>
              <button className="btn" onClick={() => setShowCustom(false)}>
                {t.cancel}
              </button>
              <button
                className="btn primary"
                onClick={() => {
                  const m = Math.max(0, Math.min(1092, parseInt(customMins, 10) || 0));
                  onAutoOff(m * 60);
                  setShowCustom(false);
                }}
              >
                {t.set}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
