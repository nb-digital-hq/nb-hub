import { invoke } from '@tauri-apps/api/core';
import type { Locale } from './i18n';
/** Estado efectivo de bandeja, host y ventana, no una preferencia supuesta. */
export interface ResidentStatus {
  trayAvailable: boolean;
  hostReady: boolean;
  windowOpen: boolean;
  exiting: boolean;
  notice: string | null;
}
/** Consulta el supervisor y actualiza el idioma de los controles nativos. */
export const residentStatus = (locale: Locale) =>
  invoke<ResidentStatus>('resident_status', { locale });
/** Pide salida ordenada; puede rechazarse mientras exista exclusión activa. */
export const quitHub = () => invoke<void>('quit_hub');
