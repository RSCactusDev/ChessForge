import { MEDAL_COLORS, type MedalRank, STAR, STAR_COLORS, TROPHY } from "./template";

/** A gold, silver or bronze medal with its place, for the printed (HTML) sheets. */
export function Medal({ rank }: { rank: MedalRank }) {
  const c = MEDAL_COLORS[rank];
  return (
    <svg viewBox="0 0 16 16" className="mr-1 inline-block size-[1.15em] align-[-0.2em]" aria-hidden>
      <circle cx="8" cy="8" r="7" fill={c.fill} stroke={c.rim} strokeWidth="1.4" />
      <text x="8" y="11.3" textAnchor="middle" fontSize="9" fontWeight="700" fill="#3b2a00">
        {rank}
      </text>
    </svg>
  );
}

export function Trophy({ className = "size-10" }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" className={className} aria-hidden>
      {TROPHY.stroked.map((d) => (
        <path key={d} d={d} fill="none" stroke={TROPHY.stroke} strokeWidth="1.6" />
      ))}
      {TROPHY.filled.map((d) => (
        <path key={d} d={d} fill={TROPHY.fill} stroke={TROPHY.stroke} strokeWidth="0.8" />
      ))}
    </svg>
  );
}

export function Star({ side }: { side: 0 | 1 }) {
  return (
    <svg viewBox="0 0 24 24" className="inline-block size-[0.8em] align-[0.05em]" aria-hidden>
      <path d={STAR} fill={STAR_COLORS[side]} />
    </svg>
  );
}
