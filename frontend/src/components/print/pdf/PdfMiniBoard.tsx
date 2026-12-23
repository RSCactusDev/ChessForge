import { G, Path, Rect, Svg } from "@react-pdf/renderer";
import type { StartPositionBoard } from "@/lib/bindings";
import {
  BOARD,
  DARK_SQUARE,
  DARK_SQUARES,
  LIGHT_SQUARE,
  PIECE_DARK,
  PIECE_LIGHT,
  PIECE_PATHS,
  startingPieces,
} from "@/lib/chessPieces";

/** The mini board (as `MiniBoard`) for PDFs. */
export function PdfMiniBoard({ position, size }: { position: StartPositionBoard; size: number }) {
  return (
    <Svg viewBox={`-2 -2 ${BOARD + 4} ${BOARD + 4}`} style={{ width: size, height: size }}>
      <Rect x={0} y={0} width={BOARD} height={BOARD} fill={LIGHT_SQUARE} />
      <Path d={DARK_SQUARES} fill={DARK_SQUARE} />
      <Rect
        x={0}
        y={0}
        width={BOARD}
        height={BOARD}
        fill="none"
        stroke={PIECE_DARK}
        strokeWidth={3}
      />
      {startingPieces(position.backRank).map(({ key, piece, white, x, y }) => {
        const { shape, detail } = PIECE_PATHS[piece];
        const line = white ? PIECE_DARK : PIECE_LIGHT;
        return (
          <G key={key} transform={`translate(${x} ${y})`}>
            <Path
              d={shape}
              fill={white ? PIECE_LIGHT : PIECE_DARK}
              stroke={line}
              strokeWidth={white ? 2 : 1}
            />
            {detail && <Path d={detail} fill="none" stroke={line} strokeWidth={1.8} />}
          </G>
        );
      })}
    </Svg>
  );
}
