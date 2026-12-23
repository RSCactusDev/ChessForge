import { useState } from "react";
import { type RatingPoint, ratingTicks } from "../lib";

const WIDTH = 720;
const HEIGHT = 220;
const LEFT = 48;
const RIGHT = 16;
const TOP = 12;
const BOTTOM = 12;

/**
 * A rating over time: one evenly spaced point per tournament. Hovering (or moving
 * with the arrow keys) reads out a point; the latest is shown otherwise.
 */
export function RatingLine({ points, label }: { points: readonly RatingPoint[]; label: string }) {
  const [active, setActive] = useState<number | null>(null);
  const last = points.length - 1;
  const shown = Math.min(active ?? last, last);
  const current = points[shown];
  if (!current) return null;

  const ticks = ratingTicks(points.map((p) => p.rating));
  const low = ticks[0] ?? 0;
  const high = ticks.at(-1) ?? 1;
  const x = (i: number) => LEFT + (last === 0 ? 0 : (i / last) * (WIDTH - LEFT - RIGHT));
  const y = (rating: number) => TOP + ((high - rating) / (high - low)) * (HEIGHT - TOP - BOTTOM);

  return (
    <figure className="grid max-w-3xl gap-2">
      <figcaption className="flex flex-wrap items-baseline gap-x-3 text-sm">
        <span className="font-semibold text-xl">{current.rating}</span>
        <span className="text-muted-foreground">{current.label}</span>
      </figcaption>
      {/* A slider, so the points can be read with the keyboard too. */}
      <div
        className="rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring"
        role="slider"
        tabIndex={0}
        aria-label={label}
        aria-valuemin={1}
        aria-valuemax={points.length}
        aria-valuenow={shown + 1}
        aria-valuetext={`${current.rating}, ${current.label}`}
        onPointerMove={(e) => {
          const box = e.currentTarget.getBoundingClientRect();
          const at = ((e.clientX - box.left) / box.width) * WIDTH;
          const i = Math.round(((at - LEFT) / (WIDTH - LEFT - RIGHT)) * last);
          setActive(Math.max(0, Math.min(last, i)));
        }}
        onPointerLeave={() => setActive(null)}
        onBlur={() => setActive(null)}
        onKeyDown={(e) => {
          const step = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1 }[e.key];
          if (step === undefined) return;
          e.preventDefault();
          setActive(Math.max(0, Math.min(last, shown + step)));
        }}
      >
        <svg aria-hidden viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="w-full">
          {ticks.map((tick) => (
            <g key={tick}>
              <line
                x1={LEFT}
                x2={WIDTH - RIGHT}
                y1={y(tick)}
                y2={y(tick)}
                className="stroke-border"
              />
              <text
                x={LEFT - 8}
                y={y(tick)}
                textAnchor="end"
                dominantBaseline="middle"
                className="fill-muted-foreground text-xs tabular-nums"
              >
                {tick}
              </text>
            </g>
          ))}
          {active !== null && (
            <line
              x1={x(shown)}
              x2={x(shown)}
              y1={TOP}
              y2={HEIGHT - BOTTOM}
              className="stroke-muted-foreground"
            />
          )}
          <polyline
            points={points.map((p, i) => `${x(i)},${y(p.rating)}`).join(" ")}
            fill="none"
            strokeWidth={2}
            strokeLinejoin="round"
            className="stroke-foreground"
          />
          {points.map((p, i) => (
            <circle
              key={p.key}
              cx={x(i)}
              cy={y(p.rating)}
              r={i === shown ? 6 : 4}
              strokeWidth={2}
              className="fill-foreground stroke-background"
            />
          ))}
        </svg>
      </div>
    </figure>
  );
}
