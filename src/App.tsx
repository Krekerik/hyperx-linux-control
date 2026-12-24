import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { tr } from "./i18n";
import { Dashboard } from "./screens/Dashboard";
import { Equalizer } from "./screens/Equalizer";
import { Settings } from "./screens/Settings";
import { EqPreset, HeadsetState, LinuxDiagnostics, PacketLogEntry } from "./types";

type Tab = "dashboard" | "equalizer" | "settings";

export function App() {
  const [tab, setTab] = useState<Tab>("dashboard");
  const [state, setState] = useState<HeadsetState | null>(null);
  const [builtins, setBuiltins] = useState<EqPreset[]>([]);
  const [diag, setDiag] = useState<LinuxDiagnostics | null>(null);
  const [logs, setLogs] = useState<PacketLogEntry[]>([]);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = (msg: string) => {
    setToast(msg);
    window.setTimeout(() => setToast(null), 3500);
  };

  useEffect(() => {
    invoke<HeadsetState>("get_state").then(setState);
    invoke<EqPreset[]>("get_builtin_presets").then(setBuiltins);
    invoke<LinuxDiagnostics>("get_linux_diagnostics").then(setDiag);
    invoke<PacketLogEntry[]>("get_logs").then(setLogs);

    const unlistenState = listen<HeadsetState>("headset-state", (e) => {
      setState(e.payload);
      invoke<LinuxDiagnostics>("get_linux_diagnostics").then(setDiag);
    });
    const unlistenLog = listen<PacketLogEntry>("packet-log", (e) => {
      setLogs((prev) => [...prev.slice(-399), e.payload]);
    });

    return () => {
      unlistenState.then((fn) => fn());
      unlistenLog.then((fn) => fn());
    };
  }, []);

  if (!state) return null;
  const t = tr(state.language);

  const statusText =
    state.connection_status === "connected"
      ? t.connected
      : state.connection_status === "demo"
      ? t.demoMode
      : state.connection_status === "dongle_only"
      ? t.dongleOnly
      : state.connection_status === "permission_denied"
      ? t.permissionDenied
      : state.connection_status === "connecting"
      ? t.connecting
      : t.disconnected;

  const dotClass =
    state.connection_status === "connected"
      ? "green"
      : state.connection_status === "demo" ||
        state.connection_status === "dongle_only" ||
        state.connection_status === "permission_denied"
      ? "amber"
      : "";

  const handleInstallUdev = async () => {
    try {
      const msg = await invoke<string>("install_udev_rules");
      showToast(msg);
      invoke<LinuxDiagnostics>("get_linux_diagnostics").then(setDiag);
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleApplyQuirk = async () => {
    try {
      const msg = await invoke<string>("apply_runtime_quirk");
      showToast(msg);
      invoke<LinuxDiagnostics>("get_linux_diagnostics").then(setDiag);
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleExportJson = async () => {
    try {
      const dest = await save({
        defaultPath: "cloud3s-eq-presets.json",
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!dest) return;
      const json = await invoke<string>("export_presets_json");
      await invoke("write_text_file", { path: dest, content: json });
      showToast("Exported JSON");
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleImportJson = async () => {
    try {
      const src = await open({
        multiple: false,
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!src || Array.isArray(src)) return;
      const raw = await invoke<string>("read_text_file", { path: src });
      await invoke("import_presets_json", { raw });
      showToast("Imported JSON");
    } catch (e) {
      showToast(String(e));
    }
  };

  return (
    <div className="shell">
      <header className="topbar">
        <div className="brand">
          <img src="/icon.png" alt="HyperX Control" />
          <span>{t.appName}</span>
        </div>

        <div className="spacer" />

        <select
          className="select"
          value={state.active_device?.id ?? ""}
          onChange={(e) => {
            const val = e.target.value;
            if (val === "demo:cloud3s") invoke("start_demo");
            else if (val === "") invoke("disconnect");
            else invoke("connect_device", { id: val });
          }}
        >
          <option value="">{t.selectDevice}</option>
          {state.discovered_devices.map((d) => (
            <option key={d.id} value={d.id}>
              {d.name} ({d.pid.toString(16).padStart(4, "0")})
            </option>
          ))}
          <option value="demo:cloud3s">{t.demoMode}</option>
        </select>

        <span className="pill">
          <span className={`dot ${dotClass}`} />
          {statusText}
        </span>

        {(state.connection_status === "connected" ||
          state.connection_status === "demo" ||
          state.connection_status === "dongle_only") && (
          <button
            className="icon-btn"
            title={t.refresh}
            onClick={() => invoke("refresh_state")}
          >
            ↻
          </button>
        )}
      </header>

      <div className="body-grid">
        <nav className="sidebar">
          <button
            className={`nav-btn ${tab === "dashboard" ? "active" : ""}`}
            onClick={() => setTab("dashboard")}
          >
            ▣ {t.tabDashboard}
          </button>
          <button
            className={`nav-btn ${tab === "equalizer" ? "active" : ""}`}
            onClick={() => setTab("equalizer")}
          >
            ≋ {t.tabEqualizer}
          </button>
          <button
            className={`nav-btn ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
          >
            ⚙ {t.tabSettings}
          </button>
        </nav>

        <main className="main">
          {toast && (
            <div className="card amber-border" style={{ padding: "10px 14px" }}>
              <div className="small" style={{ color: "var(--text)" }}>{toast}</div>
            </div>
          )}

          {tab === "dashboard" && (
            <Dashboard
              state={state}
              builtins={builtins}
              diag={diag}
              onStartDemo={() => invoke("start_demo")}
              onDisconnect={() => invoke("disconnect")}
              onRefresh={() => invoke("refresh_state")}
              onOpenEqualizer={() => setTab("equalizer")}
              onInstallUdev={handleInstallUdev}
              onApplyQuirk={handleApplyQuirk}
              onMicMute={(muted) => invoke("set_mic_mute", { muted })}
              onSidetone={(enabled) => invoke("set_sidetone", { enabled })}
              onVoicePrompts={(enabled) => invoke("set_voice_prompts", { enabled })}
              onAutoOff={(seconds) => invoke("set_auto_off", { seconds })}
            />
          )}

          {tab === "equalizer" && (
            <Equalizer
              state={state}
              builtins={builtins}
              onSelectPreset={(id) => invoke("select_preset", { id })}
              onBandChange={(band, gainDb) => invoke("set_eq_band", { band, gainDb })}
              onApply={() => invoke("apply_eq_curve", { depop: true })}
              onLiveApply={(enabled) => invoke("set_live_apply", { enabled })}
              onExtendedRange={(enabled) => invoke("set_extended_range", { enabled })}
              onSavePreset={(name) => invoke("save_custom_preset", { name })}
              onRenamePreset={(id, newName) => invoke("rename_custom_preset", { id, newName })}
              onOverwritePreset={(id) => invoke("overwrite_custom_preset", { id })}
              onDeletePreset={(id) => invoke("delete_custom_preset", { id })}
              onSetEqSlot={(slot) => invoke("set_eq_slot", { slot })}
              onImportJson={handleImportJson}
              onExportJson={handleExportJson}
            />
          )}

          {tab === "settings" && (
            <Settings
              state={state}
              diag={diag}
              logs={logs}
              onLanguage={(language) => invoke("set_language", { language })}
              onMinimizeToTray={(enabled) => invoke("set_minimize_to_tray", { enabled })}
              onAutoPoll={(enabled) => invoke("set_auto_poll", { enabled })}
              onDemoToggle={(on) => invoke(on ? "start_demo" : "disconnect")}
              onAutoOff={(seconds) => invoke("set_auto_off", { seconds })}
              onSidetoneLevel={(level) => invoke("set_sidetone_level", { level })}
              onEqSlot={(slot) => invoke("set_eq_slot", { slot })}
              onPlaybackMute={(muted) => invoke("set_playback_mute", { muted })}
              onInstallUdev={handleInstallUdev}
              onApplyQuirk={handleApplyQuirk}
              onClearLogs={() => {
                invoke("clear_logs");
                setLogs([]);
              }}
            />
          )}
        </main>
      </div>
    </div>
  );
}
