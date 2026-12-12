import { invoke } from '@tauri-apps/api/core';
import type { Locale } from './i18n';
/** Estado efectivo de bandeja, host y ventana, no una preferencia supuesta. */
export interface ResidentStatus {
  trayAvailable: boolean;
  hostReady: boolean;
  windowOpen: boolean;
  exiting: boolean;
  notice: string | null;
  keepInTray: boolean;
}
/** Consulta el supervisor y actualiza el idioma de los controles nativos; con
 * `keepInTray` cambia también si cerrar la ventana deja NB Hub en la bandeja. */
export const residentStatus = (locale: Locale, keepInTray?: boolean) =>
  invoke<ResidentStatus>('resident_status', { locale, keepInTray: keepInTray ?? null });
/** Pide salida ordenada; puede rechazarse mientras exista exclusión activa. */
export const quitHub = () => invoke<void>('quit_hub');
