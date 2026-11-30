/**
 * PanHandler → SolidCraft: file I/O around `solidcraftBundle`.
 *
 * Writes the three-file bundle into one cache folder and hands it to the share sheet,
 * so AirDrop / Files delivers the DXF (geometry, mm) and the build script together.
 * SolidCraft needs nothing installed: `solidcraft-cli run <name>.solidcraft.json --save
 * <name>.sc` rebuilds the part, and `coin_d` in that script keeps it parametric.
 */

import * as FileSystem from 'expo-file-system';
import * as Sharing from 'expo-sharing';
import { Image } from 'react-native';
import { buildBundle, SolidCraftExportBundle, SolidCraftExportInput } from './solidcraftBundle';

export type { BoundsMm, SolidCraftExportBundle, SolidCraftExportInput } from './solidcraftBundle';
export { buildBundle } from './solidcraftBundle';

export interface WrittenBundle {
  bundle: SolidCraftExportBundle;
  folder: string;
  dxfPath: string;
  scriptPath: string;
  svgPath: string;
}

export function imageSize(uri: string): Promise<{ width: number; height: number }> {
  const { promise, resolve, reject } = Promise.withResolvers<{ width: number; height: number }>();
  Image.getSize(uri, (width, height) => resolve({ width, height }), reject);
  return promise;
}

async function readPhoto(uri: string | null): Promise<{ base64: string | null; mime: string }> {
  if (!uri) return { base64: null, mime: 'image/jpeg' };
  const mime = /\.png$/i.test(uri) ? 'image/png' : 'image/jpeg';
  try {
    const base64 = await FileSystem.readAsStringAsync(uri, { encoding: FileSystem.EncodingType.Base64 });
    return { base64, mime };
  } catch {
    return { base64: null, mime };
  }
}

export async function writeBundle(
  input: SolidCraftExportInput & { imageUri?: string | null },
): Promise<WrittenBundle> {
  const photo = await readPhoto(input.imageUri ?? null);
  const bundle = buildBundle(input, photo);
  const folder = `${FileSystem.cacheDirectory}SolidCraft-${bundle.name}/`;
  if (!(await FileSystem.getInfoAsync(folder)).exists) {
    await FileSystem.makeDirectoryAsync(folder, { intermediates: true });
  }

  const dxfPath = `${folder}${bundle.name}.dxf`;
  const scriptPath = `${folder}${bundle.name}.solidcraft.json`;
  const svgPath = `${folder}${bundle.name}-trace.svg`;

  await FileSystem.writeAsStringAsync(dxfPath, bundle.dxf);
  await FileSystem.writeAsStringAsync(scriptPath, bundle.script);
  await FileSystem.writeAsStringAsync(svgPath, bundle.svg);

  return { bundle, folder, dxfPath, scriptPath, svgPath };
}

/** Writes the bundle and opens the share sheet on the DXF (the file to send to SolidCraft). */
export async function exportToSolidCraft(
  input: SolidCraftExportInput & { imageUri?: string | null },
): Promise<WrittenBundle> {
  const written = await writeBundle(input);
  if (await Sharing.isAvailableAsync()) {
    await Sharing.shareAsync(written.dxfPath, {
      mimeType: 'application/dxf',
      dialogTitle: `${written.bundle.name} → SolidCraft`,
      UTI: 'public.dxf',
    });
  }
  return written;
}
