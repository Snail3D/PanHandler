/* tslint:disable */
/* eslint-disable */

/**
 * Builds the SolidCraft bundle from a session JSON (`geometry::Session`).
 */
export function build_bundle_json(session_json: string, thickness_mm: number, photo_base64?: string | null, photo_mime?: string | null): string;

/**
 * Pixels-per-millimetre for a fitted coin.
 */
export function calibration_from_fit_json(radius_px: number, coin_diameter_mm: number): string;

/**
 * Alignment and stability for the camera screen: the auto-capture decision.
 */
export function capture_json(beta: number, gamma: number, recent_tilts_json: string, recent_accel_json: string): string;

/**
 * Exact-name lookup, matching the app's `getCoinByName`.
 */
export function coin_by_name_json(name: string): string;

/**
 * The coin table as JSON, for the web app's picker.
 */
export function coins_json(): string;

/**
 * Detects a closed polygon ending at the last of `segments_json`
 * (`[{"id": "...", "a": [x, y], "b": [x, y]}, ...]`).
 */
export function detect_polygon_json(segments_json: string, last_id: string): string;

/**
 * Locates the coin under a tap.
 *
 * `rgba` is the photo as 4 bytes per pixel, row-major, `width * height * 4` bytes — exactly
 * what a canvas `getImageData` or Skia `readPixels` produces.
 */
export function fit_coin_json(rgba: Uint8Array | number[], width: number, height: number, seed_x: number, seed_y: number): string;

/**
 * Formats one length with the app's rules, so the UI never re-implements them.
 */
export function format_length_json(value: number, unit: string, system: string): string;

/**
 * The vibration pattern for a tool switch, in the Vibration API's flat form.
 */
export function haptic_json(mode: string): string;

/**
 * The camera level from device tilt: bubble position, glow and the nudge to show.
 */
export function level_json(beta: number, gamma: number): string;

/**
 * The palette for one mode, as `[{"main": "#3B82F6", "name": "Blue"}, ...]`.
 */
export function palette_json(mode: string): string;

/**
 * Measures every measurement in a session, formatted for display.
 *
 * `depths` is a parallel array of depth values (in the calibration unit); pass `null` entries
 * where no depth was entered.
 */
export function read_session_json(session_json: string, depths_json: string, unit_system: string): string;

/**
 * Coin search, matching the app's `searchCoins`.
 */
export function search_coins_json(query: string): string;

/**
 * Snaps a cursor to horizontal or vertical alignment with the first point.
 */
export function snap_json(first_x: number, first_y: number, cursor_x: number, cursor_y: number): string;

/**
 * The session theme for an index, so the web build wears the app's colours.
 */
export function theme_json(index: number): string;

/**
 * Screen → image coordinates under a pinch/pan/rotate transform.
 */
export function to_image_json(screen_x: number, screen_y: number, scale: number, tx: number, ty: number, rotation: number): string;

/**
 * Pixels-per-mm for a verbal (map-scale) calibration.
 */
export function verbal_scale_json(screen_distance: number, screen_unit: string, real_distance: number, real_unit: string, image_width: number): string;

/**
 * The version this build reports, so the web app can show it and refuse a stale cache.
 */
export function version(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly build_bundle_json: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly calibration_from_fit_json: (a: number, b: number) => [number, number];
    readonly capture_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly coin_by_name_json: (a: number, b: number) => [number, number];
    readonly coins_json: () => [number, number];
    readonly detect_polygon_json: (a: number, b: number, c: number, d: number) => [number, number];
    readonly fit_coin_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly format_length_json: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly haptic_json: (a: number, b: number) => [number, number];
    readonly level_json: (a: number, b: number) => [number, number];
    readonly palette_json: (a: number, b: number) => [number, number];
    readonly read_session_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly search_coins_json: (a: number, b: number) => [number, number];
    readonly snap_json: (a: number, b: number, c: number, d: number) => [number, number];
    readonly theme_json: (a: number) => [number, number];
    readonly to_image_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly verbal_scale_json: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly version: () => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
