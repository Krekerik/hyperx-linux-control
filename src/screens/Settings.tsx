import { useState } from "react";
import { tr } from "../i18n";
import { HeadsetState, LinuxDiagnostics, PacketLogEntry } from "../types";

interface SettingsProps {
  state: HeadsetState;
  diag: LinuxDiagnostics | null;
  logs: PacketLogEntry[];
  onLanguage: (lang: string) => void;
  onMinimizeToTray: (v: boolean) => void;
  onAutoPoll: (v: boolean) => void;
  onDemoToggle: (v: boolean) => void;
  onAutoOff: (sec: number) => void;
  onSidetoneLevel: (lvl: number) => void;
  onEqSlot: (slot: number) => void;
  onPlaybackMute: (v: boolean) => void;
  onInstallUdev: () => void;
  onApplyQuirk: () => void;
  onClearLogs: () => void;
}

export function Settings({
  state,
  diag,
  logs,
  onLanguage,
  onMinimizeToTray,
  onAutoPoll,
  onDemoToggle,
  onAutoOff,
  onSidetoneLevel,
  onEqSlot,
  onPlaybackMute,
  onInstallUdev,
  onApplyQuirk,
  onClearLogs,
}: SettingsProps) {
  const t = tr(state.language);
  const [customMins, setCustomMins] = useState("20");
  const [showLog, setShowLog] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const isLive =
    state.connection_status === "connected" || state.connection_status === "demo";
  const caps = state.capabilities;

  const copyText = async (key: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedKey(key);
      window.setTimeout(() => setCopiedKey(null), 1500);
    } catch {
      /* ignore */
    }
  };

  const logText = logs
    .map((e) => {
      const pfx =
        e.direction === "tx"
          ? "→"
          : e.direction === "rx"
          ? "←"
          : e.direction === "ev"
          ? "★"
          : e.direction === "er"
          ? "✖"
          : "·";
      return e.hex ? `${pfx} ${e.summary} [${e.hex}]` : `${pfx} ${e.summary}`;
    })
    .join("\n");

  return (
    <>
      {isLive && (
        <div className="card">
          <div className="card-title">{t.advancedHeadset}</div>

          {caps.has_auto_off && (
            <div className="row-between">
              <span>{t.customAutoOff}</span>
              <div className="row">
                <input
                  className="input"
                  style={{ width: 90 }}
                  type="number"
                  min={0}
                  max={1092}
                  value={customMins}
                  onChange={(e) => setCustomMins(e.target.value)}
                />
                <button
                  className="btn primary sm"
                  onClick={() => onAutoOff(Math.max(0, Math.min(1092, parseInt(customMins, 10) || 0)) * 60)}
                >
                  {t.set}
                </button>
              </div>
            </div>
          )}

          {caps.has_sidetone_level && caps.sidetone_level_range && (
            <div className="row-between">
              <span>{t.sidetoneLevel}</span>
              <div className="row">
                <input
                  type="range"
                  min={caps.sidetone_level_range[0]}
                  max={caps.sidetone_level_range[1]}
                  value={state.sidetone_level ?? 0}
                  onChange={(e) => onSidetoneLevel(Number(e.target.value))}
                />
                <span className="small" style={{ width: 28, textAlign: "right" }}>
                  {state.sidetone_level ?? 0}
                </span>
              </div>
            </div>
          )}

          {caps.has_eq_slot && caps.eq_slot_range && (
            <div className="row-between">
              <span>{t.eqSlotTitle}</span>
              <div className="row">
                {Array.from(
                  { length: caps.eq_slot_range[1] - caps.eq_slot_range[0] + 1 },
                  (_, i) => caps.eq_slot_range![0] + i
                ).map((s) => (
                  <button
                    key={s}
                    className={`chip ${state.eq_slot === s ? "selected" : ""}`}
                    onClick={() => onEqSlot(s)}
                  >
                    {s}
                  </button>
                ))}
              </div>
            </div>
          )}

          {caps.has_playback_mute && (
            <div className="row-between">
              <span>{t.playbackMute}</span>
              <label className="switch">
                <input
                  type="checkbox"
                  checked={state.playback_muted === true}
                  onChange={(e) => onPlaybackMute(e.target.checked)}
                />
                <span className="slider" />
              </label>
            </div>
          )}

          {caps.has_mic_boom && (
            <div className="row-between small">
              <span>{t.micBoom}</span>
              <span>{state.mic_boom_raw != null ? `raw ${state.mic_boom_raw}` : "—"}</span>
            </div>
          )}
          {state.raw_info_hex && (
            <div className="row-between small">
              <span>{t.rawInfo}</span>
              <code>{state.raw_info_hex}</code>
            </div>
          )}
        </div>
      )}

      <div className="card">
        <div className="card-title">{t.appSettings}</div>

        <div className="row-between">
          <span>{t.language}</span>
          <div className="row">
            <button
              className={`chip ${state.language !== "cs" ? "selected" : ""}`}
              onClick={() => onLanguage("en")}
            >
              English
            </button>
            <button
              className={`chip ${state.language === "cs" ? "selected" : ""}`}
              onClick={() => onLanguage("cs")}
            >
              Čeština
            </button>
          </div>
        </div>

        <div className="row-between">
          <span>{t.minimizeToTray}</span>
          <label className="switch">
            <input
              type="checkbox"
              checked={state.minimize_to_tray}
              onChange={(e) => onMinimizeToTray(e.target.checked)}
            />
            <span className="slider" />
          </label>
        </div>

        <div className="row-between">
          <span>{t.autoPoll}</span>
          <label className="switch">
            <input
              type="checkbox"
              checked={state.auto_poll}
              onChange={(e) => onAutoPoll(e.target.checked)}
            />
            <span className="slider" />
          </label>
        </div>

        <div className="row-between">
          <span>{t.demoMode}</span>
          <label className="switch">
            <input
              type="checkbox"
              checked={state.connection_status === "demo"}
              onChange={(e) => onDemoToggle(e.target.checked)}
            />
            <span className="slider" />
          </label>
        </div>
      </div>

      {diag && (
        <div className="card">
          <div className="card-title">{t.linuxSetup}</div>
          <div className="row-between small">
            <span>{t.kernelVersion}</span>
            <code>{diag.kernel_version}</code>
          </div>
          <div className="row-between small">
            <span>{t.udevStatus}</span>
            <span className={`pill ${diag.udev_rules_installed ? "green" : "amber"}`}>
              {diag.udev_rules_installed ? t.installed : t.missing}
            </span>
          </div>
          <div className="row-between small">
            <span>{t.quirkStatus}</span>
            <span className={`pill ${diag.cloud3s_quirk_active ? "green" : "amber"}`}>
              {diag.cloud3s_quirk_active ? t.active : t.missing}
            </span>
          </div>
          <div className="row">
            <button className="btn sm" onClick={onInstallUdev}>
              {t.installUdev} (pkexec)
            </button>
            <button className="btn sm" onClick={onApplyQuirk}>
              {t.applyQuirk} (pkexec)
            </button>
          </div>
          <div className="small">{t.permanentParam}:</div>
          <div className="row-between code-box">
            <span>{diag.permanent_kernel_param}</span>
            <button
              className="btn sm"
              onClick={() => copyText("param", diag.permanent_kernel_param)}
            >
              {copiedKey === "param" ? t.copied : t.copy}
            </button>
          </div>
        </div>
      )}

      <div className="card">
        <div
          className="row-between"
          style={{ cursor: "pointer" }}
          onClick={() => setShowLog((v) => !v)}
        >
          <div className="card-title">{t.hidLog}</div>
          <span className="small">{showLog ? "▲" : "▼"}</span>
        </div>
        {showLog && (
          <>
            <div className="log-box">
              {logs.length === 0
                ? t.noLogs
                : logs.map((e, i) => (
                    <div key={i} className={`log-${e.direction}`}>
                      {e.direction === "tx" ? "→" : e.direction === "rx" ? "←" : e.direction === "ev" ? "★" : e.direction === "er" ? "✖" : "·"}{" "}
                      {e.summary}
                      {e.hex ? ` [${e.hex}]` : ""}
                    </div>
                  ))}
            </div>
            <div className="row">
              <button className="btn sm" onClick={() => copyText("log", logText)}>
                {copiedKey === "log" ? t.copied : t.copy}
              </button>
              <button className="btn sm" onClick={onClearLogs}>
                {t.clear}
              </button>
            </div>
          </>
        )}
      </div>
    </>
  );
}
