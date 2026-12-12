import { version } from "../../package.json";

/**
 * The version shown in About. Kept equal in frontend/package.json, the workspace
 * Cargo.toml and apps/desktop/tauri.conf.json (a test checks this).
 */
export const APP_VERSION = version;

/**
 * The project page. The app may open only this address
 * (apps/desktop/capabilities/default.json, `opener:allow-open-url`).
 */
export const SOURCE_URL = "https://github.com/RSCactusDev/ChessForge";
