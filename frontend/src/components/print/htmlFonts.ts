import nunitoRegular from "@expo-google-fonts/nunito/400Regular/Nunito_400Regular.ttf?url";
import nunitoBold from "@expo-google-fonts/nunito/700Bold/Nunito_700Bold.ttf?url";

let loaded = false;

/** Loads Nunito (OFL; covers ą č ę ė į š ų ū ž and ½) for the charming print view. */
export function loadCharmingFont() {
  if (loaded || typeof FontFace === "undefined") return;
  loaded = true;
  for (const [url, weight] of [
    [nunitoRegular, "400"],
    [nunitoBold, "700"],
  ] as const) {
    const face = new FontFace("Nunito", `url(${url})`, { weight });
    document.fonts.add(face);
    void face.load();
  }
}
