import React, { useRef } from "react";

interface VerticalEqSliderProps {
  value: number;
  maxRange: number;
  onChange: (value: number) => void;
}

export function VerticalEqSlider({ value, maxRange, onChange }: VerticalEqSliderProps) {
  const trackRef = useRef<HTMLDivElement>(null);

  const calcValue = (clientY: number) => {
    const el = trackRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const pad = 8;
    const usable = Math.max(1, rect.height - pad * 2);
    const norm = 1 - Math.max(0, Math.min(1, (clientY - rect.top - pad) / usable));
    const rawDb = (norm * 2 - 1) * maxRange;
    const stepped = Math.round(rawDb * 2) / 2;
    onChange(stepped);
  };

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    calcValue(e.clientY);
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.buttons !== 1) return;
    calcValue(e.clientY);
  };

  const norm = Math.max(-1, Math.min(1, value / maxRange)); // -1..1
  const pct = (1 - (norm + 1) / 2) * 100; // 0% top, 100% bottom
  const topPct = Math.min(50, pct);
  const heightPct = Math.abs(50 - pct);

  return (
    <div
      ref={trackRef}
      className="vslider-track"
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
    >
      <div className="vslider-rail" />
      <div
        className="vslider-fill"
        style={{
          top: `calc(8px + (100% - 16px) * ${topPct / 100})`,
          height: `calc((100% - 16px) * ${heightPct / 100})`,
        }}
      />
      <div
        className="vslider-thumb"
        style={{ top: `calc(8px + (100% - 16px) * ${pct / 100})` }}
      />
    </div>
  );
}
