interface EqCurveSvgProps {
  gains: number[];
  maxRange: number;
  height?: number;
  showGrid?: boolean;
  showDots?: boolean;
}

export function EqCurveSvg({
  gains,
  maxRange,
  height = 88,
  showGrid = true,
  showDots = true,
}: EqCurveSvgProps) {
  const w = 320;
  const h = height;
  const padY = showGrid ? 10 : 4;
  const usable = h - padY * 2;
  const midY = h / 2;
  const safeRange = Math.max(1, maxRange);

  const pts = Array.from({ length: 10 }, (_, i) => {
    const g = Math.max(-safeRange, Math.min(safeRange, gains[i] ?? 0));
    const x = (i / 9) * w;
    const y = midY - (g / safeRange) * (usable / 2);
    return { x, y };
  });

  let d = `M ${pts[0].x} ${pts[0].y}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const p0 = pts[i];
    const p1 = pts[i + 1];
    const cx = (p0.x + p1.x) / 2;
    d += ` C ${cx} ${p0.y}, ${cx} ${p1.y}, ${p1.x} ${p1.y}`;
  }
  const fillD = `${d} L ${pts[pts.length - 1].x} ${midY} L ${pts[0].x} ${midY} Z`;

  return (
    <svg
      viewBox={`0 0 ${w} ${h}`}
      preserveAspectRatio="none"
      style={{ width: "100%", height: `${h}px`, display: "block" }}
    >
      <defs>
        <linearGradient id="eqGrad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor="#E61E32" stopOpacity="0.30" />
          <stop offset="100%" stopColor="#E61E32" stopOpacity="0.02" />
        </linearGradient>
      </defs>
      {showGrid &&
        [-1, -0.5, 0, 0.5, 1].map((s) => {
          const y = midY - s * (usable / 2);
          return (
            <line
              key={s}
              x1={0}
              y1={y}
              x2={w}
              y2={y}
              stroke="#2C3240"
              strokeWidth={s === 0 ? 1.4 : 0.7}
              strokeOpacity={s === 0 ? 0.9 : 0.45}
            />
          );
        })}
      {!showGrid && (
        <line x1={0} y1={midY} x2={w} y2={midY} stroke="#2C3240" strokeWidth={1} strokeOpacity={0.6} />
      )}
      <path d={fillD} fill="url(#eqGrad)" />
      <path d={d} fill="none" stroke="#E61E32" strokeWidth={showGrid ? 2.4 : 1.7} strokeLinecap="round" />
      {showDots &&
        pts.map((p, i) => (
          <circle key={i} cx={p.x} cy={p.y} r={3.2} fill="#E61E32" />
        ))}
    </svg>
  );
}
