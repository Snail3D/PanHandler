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
 * Exact-name lookup, matching the app's `getCoinByName`.
 */
export function coin_by_name_json(name: string): string;

/**
 * The coin table as JSON, for the web app's picker.
 */
export function coins_json(): string;

/**
 * Locates the coin under a tap.
 *
 * `rgba` is the photo as 4 bytes per pixel, row-major, `width * height * 4` bytes — exactly
 * what a canvas `getImageData` or Skia `readPixels` produces.
 */
export function fit_coin_json(rgba: Uint8Array | number[], width: number, height: number, seed_x: number, seed_y: number): string;

/**
 * Coin search, matching the app's `searchCoins`.
 */
export function search_coins_json(query: string): string;

/**
 * The version this build reports, so the web app can show it and refuse a stale cache.
 */
export function version(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly build_bundle_json: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly calibration_from_fit_json: (a: number, b: number) => [number, number];
    readonly coin_by_name_json: (a: number, b: number) => [number, number];
    readonly coins_json: () => [number, number];
    readonly fit_coin_json: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly search_coins_json: (a: number, b: number) => [number, number];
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
