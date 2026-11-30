/**
 * Decoding a photo into luminance for `fitCoin`, using the Skia that PanHandler already ships.
 *
 * Large photos are downscaled before the scan: a 12 MP capture costs ~50 ms of pixel copy,
 * while the fit only needs enough resolution to place the coin edge to ~1 %. A 1600 px long
 * side keeps a 19 mm penny above 60 px across, which is plenty.
 */

import { Skia, ColorType, AlphaType, type SkImage } from '@shopify/react-native-skia';
import { Gray, rgbaLuma } from './coinFit';

const MAX_SIDE = 1600;

export interface LumaImage {
  gray: Gray;
  width: number;
  height: number;
  /** Scale from the original image to this luma buffer. */
  scale: number;
}

async function toImage(uri: string, originalWidth: number, originalHeight: number): Promise<SkImage | null> {
  const data = await Skia.Data.fromURI(uri);
  const encoded = Skia.Image.MakeImageFromEncoded(data);
  if (!encoded) return null;

  const longest = Math.max(originalWidth, originalHeight);
  if (longest <= MAX_SIDE) return encoded;

  const scale = MAX_SIDE / longest;
  const width = Math.max(1, Math.round(originalWidth * scale));
  const height = Math.max(1, Math.round(originalHeight * scale));
  const surface = Skia.Surface.MakeOffscreen(width, height);
  if (!surface) return encoded;
  const canvas = surface.getCanvas();
  canvas.drawImageRect(
    encoded,
    { x: 0, y: 0, width: encoded.width(), height: encoded.height() },
    { x: 0, y: 0, width, height },
    Skia.Paint(),
  );
  surface.flush();
  return surface.makeImageSnapshot();
}

/**
 * Luminance accessor over the photo, plus the scale needed to map fit results back to
 * original image pixels.
 */
export async function lumaFromUri(uri: string, originalWidth: number, originalHeight: number): Promise<LumaImage | null> {
  try {
    const image = await toImage(uri, originalWidth, originalHeight);
    if (!image) return null;
    const width = image.width();
    const height = image.height();
    const pixels = image.readPixels(0, 0, {
      width,
      height,
      colorType: ColorType.RGBA_8888,
      alphaType: AlphaType.Unpremul,
    });
    if (!pixels) return null;
    const rgba = pixels instanceof Float32Array ? new Uint8Array(pixels.buffer) : pixels;
    return {
      gray: rgbaLuma(rgba, width, height),
      width,
      height,
      scale: width / originalWidth,
    };
  } catch {
    return null;
  }
}
