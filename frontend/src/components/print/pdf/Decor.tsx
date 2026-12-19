import { Path, Svg, Text, View } from "@react-pdf/renderer";
import { MEDAL_COLORS, type MedalRank, STAR, STAR_COLORS, TROPHY } from "../template";

/** A gold, silver or bronze medal with its place (the PDF font has no medal symbols). */
export function PdfMedal({ rank, size = 10 }: { rank: MedalRank; size?: number }) {
  const c = MEDAL_COLORS[rank];
  return (
    <View
      style={{
        width: size,
        height: size,
        borderRadius: size / 2,
        backgroundColor: c.fill,
        borderWidth: 0.8,
        borderColor: c.rim,
        alignItems: "center",
        justifyContent: "center",
        marginRight: 2,
      }}
    >
      <Text
        style={{
          fontSize: size * 0.62,
          fontWeight: 700,
          color: "#3b2a00",
          lineHeight: 1,
          marginTop: -size * 0.12,
        }}
      >
        {rank}
      </Text>
    </View>
  );
}

export function PdfTrophy({ size = 30 }: { size?: number }) {
  return (
    <Svg viewBox="0 0 24 24" style={{ width: size, height: size }}>
      {TROPHY.stroked.map((d) => (
        <Path key={d} d={d} fill="none" stroke={TROPHY.stroke} strokeWidth={1.6} />
      ))}
      {TROPHY.filled.map((d) => (
        <Path key={d} d={d} fill={TROPHY.fill} stroke={TROPHY.stroke} strokeWidth={0.8} />
      ))}
    </Svg>
  );
}

export function PdfStar({ side, size = 10 }: { side: 0 | 1; size?: number }) {
  return (
    <Svg viewBox="0 0 24 24" style={{ width: size, height: size }}>
      <Path d={STAR} fill={STAR_COLORS[side]} />
    </Svg>
  );
}
