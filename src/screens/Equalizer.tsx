import { useMemo, useRef, useState } from "react";
import { EqCurveSvg } from "../components/EqCurveSvg";
import { VerticalEqSlider } from "../components/VerticalEqSlider";
import { tr } from "../i18n";
import { EQ_BANDS_HZ, EqCategory, EqPreset, HeadsetState } from "../types";

interface EqualizerProps {
  state: HeadsetState;
  builtins: EqPreset[];
  onSelectPreset: (id: string) => void;
  onBandChange: (band: number, db: number) => void;
  onApply: () => void;
  onLiveApply: (v: boolean) => void;
  onExtendedRange: (v: boolean) => void;
  onSavePreset: (name: string) => void;
  onRenamePreset: (id: string, name: string) => void;
  onOverwritePreset: (id: string) => void;
  onDeletePreset: (id: string) => void;
  onSetEqSlot: (slot: number) => void;
  onImportJson: () => void;
  onExportJson: () => void;
}

export function Equalizer({
  state,
  builtins,
  onSelectPreset,
  onBandChange,
  onApply,
  onLiveApply,
  onExtendedRange,
  onSavePreset,
  onRenamePreset,
  onOverwritePreset,
  onDeletePreset,
  onSetEqSlot,
  onImportJson,
  onExportJson,
}: EqualizerProps) {
  const t = tr(state.language);
  const [category, setCategory] = useState<EqCategory>("all");
  const [showSave, setShowSave] = useState(false);
  const [saveName, setSaveName] = useState("");
  const [renaming, setRenaming] = useState<EqPreset | null>(null);
  const debounceRefs = useRef<Record<number, number>>({});

  const isLive =
    state.connection_status === "connected" || state.connection_status === "demo";
  const maxRange = state.eq_extended_range ? 12 : 8;

  const allPresets = useMemo(
    () => [...state.custom_presets, ...builtins],
    [state.custom_presets, builtins]
  );

  const visible = useMemo(() => {
    if (category === "all") return allPresets;
    if (category === "custom") return allPresets.filter((p) => !p.is_built_in);
    return allPresets.filter((p) => p.category === category);
  }, [allPresets, category]);

  const selectedCustom = state.custom_presets.find((p) => p.id === state.active_preset_id);

  // If a non-EQ headset is connected
  if (isLive && !state.capabilities.has_eq_10band) {
    if (state.capabilities.has_eq_slot && state.capabilities.eq_slot_range) {
      const [lo, hi] = state.capabilities.eq_slot_range;
      const slots = Array.from({ length: hi - lo + 1 }, (_, i) => lo + i);
      return (
        <div className="card">
          <div className="card-title">{t.eqSlotTitle}</div>
          <div className="row">
            {slots.map((s) => (
              <button
                key={s}
                className={`chip ${state.eq_slot === s ? "selected" : ""}`}
                onClick={() => onSetEqSlot(s)}
              >
                Preset {s}
              </button>
            ))}
          </div>
        </div>
      );
    }
    return (
      <div className="card">
        <div className="card-title">{t.tabEqualizer}</div>
        <div className="muted">{t.eqNotSupported}</div>
      </div>
    );
  }

  const handleSlider = (band: number, db: number) => {
    window.clearTimeout(debounceRefs.current[band]);
    debounceRefs.current[band] = window.setTimeout(() => {
      onBandChange(band, db);
    }, 30);
  };

  const categories: { key: EqCategory; label: string }[] = [
    { key: "all", label: t.catAll },
    { key: "custom", label: t.catCustom },
    { key: "fps", label: t.catFps },
    { key: "games", label: t.catGames },
    { key: "movies_voice", label: t.catMovies },
    { key: "music", label: t.catMusic },
    { key: "hyperx", label: t.catHyperx },
  ];

  return (
    <>
      <div className="row-between">
        <div className="row">
          {categories.map((c) => (
            <button
              key={c.key}
              className={`chip ${category === c.key ? "selected" : ""}`}
              onClick={() => setCategory(c.key)}
            >
              {c.label}
            </button>
          ))}
        </div>
        <div className="row">
          <span className="small">{t.eqLive}</span>
          <label className="switch">
            <input
              type="checkbox"
              checked={state.eq_live_apply}
              onChange={(e) => onLiveApply(e.target.checked)}
            />
            <span className="slider" />
          </label>
          <label className="row small" style={{ gap: 6, cursor: "pointer" }}>
            <input
              type="checkbox"
              checked={state.eq_extended_range}
              onChange={(e) => onExtendedRange(e.target.checked)}
            />
            {t.eqExtended}
          </label>
        </div>
      </div>

      <div className="preset-grid">
        {visible.map((p) => (
          <div
            key={p.id}
            className={`preset-card ${state.active_preset_id === p.id ? "selected" : ""}`}
            onClick={() => onSelectPreset(p.id)}
          >
            <div className="row-between">
              <div className="preset-name">{p.name}</div>
              {!p.is_built_in && (
                <div className="row" style={{ gap: 4 }}>
                  <button
                    className="btn sm"
                    style={{ padding: "2px 6px" }}
                    onClick={(e) => {
                      e.stopPropagation();
                      setRenaming(p);
                      setSaveName(p.name);
                    }}
                  >
                    ✎
                  </button>
                  <button
                    className="btn sm"
                    style={{ padding: "2px 6px" }}
                    onClick={(e) => {
                      e.stopPropagation();
                      onDeletePreset(p.id);
                    }}
                  >
                    ✕
                  </button>
                </div>
              )}
            </div>
            <EqCurveSvg
              gains={p.gains}
              maxRange={Math.max(maxRange, ...p.gains.map(Math.abs))}
              height={34}
              showGrid={false}
              showDots={false}
            />
          </div>
        ))}
      </div>

      <div className="card">
        <div className="row-between">
          <span className="small">+{maxRange} dB</span>
          <span className={`pill ${state.eq_sync_status === "applied" ? "green" : ""}`}>
            {state.eq_sync_status === "applied"
              ? t.eqApplied
              : state.eq_sync_status === "modified"
              ? t.eqModified
              : t.eqLocal}
          </span>
          <span className="small">-{maxRange} dB</span>
        </div>

        <EqCurveSvg gains={state.eq_gains} maxRange={maxRange} height={104} />

        <div className="eq-sliders">
          {EQ_BANDS_HZ.map((hz, i) => {
            const g = state.eq_gains[i] ?? 0;
            const freq = hz >= 1000 ? `${hz / 1000}k` : String(hz);
            return (
              <div key={hz} className="eq-band">
                <span className="eq-db">{g > 0 ? `+${g.toFixed(1)}` : g.toFixed(1)}</span>
                <VerticalEqSlider
                  value={g}
                  maxRange={maxRange}
                  onChange={(v) => handleSlider(i, v)}
                />
                <span className="eq-freq">{freq}</span>
              </div>
            );
          })}
        </div>

        <div className="row-between" style={{ paddingTop: 8 }}>
          <div className="row">
            <button className="btn primary" disabled={!isLive} onClick={onApply}>
              {t.eqApply}
            </button>
            <button className="btn" onClick={() => onSelectPreset("music_flat")}>
              {t.eqFlat}
            </button>
            <button
              className="btn"
              onClick={() => {
                setSaveName("");
                setShowSave(true);
              }}
            >
              {t.eqSave}
            </button>
            {selectedCustom && (
              <button className="btn" onClick={() => onOverwritePreset(selectedCustom.id)}>
                {t.eqOverwrite}
              </button>
            )}
          </div>
          <div className="row">
            <button className="btn sm" onClick={onImportJson}>
              {t.eqImport}
            </button>
            <button className="btn sm" onClick={onExportJson}>
              {t.eqExport}
            </button>
          </div>
        </div>
      </div>

      {showSave && (
        <div className="modal-backdrop" onClick={() => setShowSave(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="card-title">{t.eqSave}</div>
            <input
              className="input"
              autoFocus
              value={saveName}
              onChange={(e) => setSaveName(e.target.value)}
            />
            <div className="row" style={{ justifyContent: "flex-end" }}>
              <button className="btn" onClick={() => setShowSave(false)}>
                {t.cancel}
              </button>
              <button
                className="btn primary"
                disabled={!saveName.trim()}
                onClick={() => {
                  onSavePreset(saveName.trim());
                  setShowSave(false);
                }}
              >
                {t.save}
              </button>
            </div>
          </div>
        </div>
      )}

      {renaming && (
        <div className="modal-backdrop" onClick={() => setRenaming(null)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <div className="card-title">{t.eqRename}</div>
            <input
              className="input"
              autoFocus
              value={saveName}
              onChange={(e) => setSaveName(e.target.value)}
            />
            <div className="row" style={{ justifyContent: "flex-end" }}>
              <button className="btn" onClick={() => setRenaming(null)}>
                {t.cancel}
              </button>
              <button
                className="btn primary"
                disabled={!saveName.trim()}
                onClick={() => {
                  onRenamePreset(renaming.id, saveName.trim());
                  setRenaming(null);
                }}
              >
                {t.save}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
