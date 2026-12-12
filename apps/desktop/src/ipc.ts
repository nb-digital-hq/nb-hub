import { invoke } from '@tauri-apps/api/core';
/** Apps con contrato real de selección/distribución de escritorio; no incluye las próximas. */
export type AppId = 'nb.sound' | 'nb.books' | 'nb.selfcare';
/** Presencia y selección de un ejecutable, independientes del permiso sobre sus datos. */
export interface AppInfo {
  id: import('./catalog').CatalogId;
  installed: boolean;
  linked: boolean;
  detected: boolean;
  source: 'standard' | 'desktop' | 'appimage' | 'bundle' | 'registry' | 'manual' | 'managed' | null;
  candidateCount: number;
  selectionMissing: boolean;
  version: string | null;
}
/** Inventario y salud confirmados por el supervisor nativo. */
export interface Overview {
  apps: AppInfo[];
  hostReady: boolean;
  soundConnected: boolean;
  soundAuthorized: boolean;
  soundRevoked: boolean;
  booksConnected: boolean;
  booksAuthorized: boolean;
  booksRevoked: boolean;
  selfcareConnected: boolean;
  selfcareAuthorized: boolean;
  selfcareRevoked: boolean;
  platform: string;
  discovery: { ready: boolean; watching: boolean; limited: boolean; revision: number };
}
/** Perfil local del usuario e identidad de este equipo detectados desde el sistema operativo. */
export interface UserProfile {
  name: string;
  osName: string;
  isCustomName: boolean;
  photoDataUrl: string | null;
  hasOsPhoto: boolean;
  isCustomPhoto: boolean;
  deviceName: string;
  osDeviceName: string;
  isCustomDeviceName: boolean;
}
/** Lee el perfil efectivo del usuario y el nombre de este equipo. */
export const userProfile = () => invoke<UserProfile>('user_profile');
/** Guarda un nombre de usuario personalizado o restaura el del sistema. */
export const setUserName = (name: string) => invoke<UserProfile>('set_user_name', { name });
/** Restaura el nombre de usuario detectado del sistema operativo. */
export const restoreUserName = () => invoke<UserProfile>('restore_user_name');
/** Selecciona una foto local para el perfil mediante diálogo nativo. */
export const chooseUserPhoto = () => invoke<UserProfile | null>('choose_user_photo');
/** Restaura la foto del sistema o retira la personalizada. */
export const restoreUserPhoto = () => invoke<UserProfile>('restore_user_photo');
/** Guarda un nombre personalizado para este equipo. */
export const setDeviceName = (name: string) => invoke<UserProfile>('set_device_name', { name });
/** Restaura el nombre del equipo detectado del sistema operativo. */
export const restoreDeviceName = () => invoke<UserProfile>('restore_device_name');
/** Época y secuencia que el propietario compara al persistir un cambio. */
export interface Revision {
  epoch: string;
  sequence: number;
}
/** Valor de frecuencia confirmado por Sound junto con su revisión. */
export interface Frequency {
  cadaDias: number;
  revision: Revision;
}
/** Solicita un barrido acotado sin ejecutar candidatos. */
export const rescanApplications = () => invoke<void>('rescan_applications');
/** Selecciona solo un candidato perteneciente a la revisión de inventario indicada. */
export const useDetectedApp = (id: AppId, revision: number) =>
  invoke<void>('use_detected_app', { id, revision });
/** Consulta estado real sin abrir automáticamente aplicaciones. */
export const overview = () => invoke<Overview>('overview');
/** Pide selección mediante diálogo nativo; no concede acceso a datos. */
export const chooseApp = (id: AppId) => invoke<boolean>('choose_app', { id });
/** Abre únicamente el ejecutable previamente confirmado de la app. */
export const openApp = (id: AppId) => invoke<boolean>('open_app', { id });
/** Solicita consentimiento real a Sound para activar su puerto propietario. */
export const connectSound = () => invoke<void>('connect_sound', { consent: true });
/** Retira la autorización y las capacidades del propietario conectado. */
export const disconnectSound = () => invoke<void>('disconnect_sound');
/** Solicita consentimiento real a NB Books para activar su puerto propietario. */
export const connectBooks = () => invoke<void>('connect_books', { consent: true });
/** Retira la autorización y las capacidades conectadas de NB Books. */
export const disconnectBooks = () => invoke<void>('disconnect_books');
/** Solicita consentimiento real a NB SelfCare; solo comparte la frecuencia de sus copias. */
export const connectSelfcare = () => invoke<void>('connect_selfcare', { consent: true });
/** Retira la autorización y las capacidades conectadas de NB SelfCare. */
export const disconnectSelfcare = () => invoke<void>('disconnect_selfcare');
/** Conecta la aplicación indicada con su comando propio. */
export const connectApp = (id: 'nb.sound' | 'nb.books' | 'nb.selfcare') =>
  id === 'nb.books' ? connectBooks() : id === 'nb.selfcare' ? connectSelfcare() : connectSound();
/** Desconecta la aplicación indicada con su comando propio. */
export const disconnectApp = (id: 'nb.sound' | 'nb.books' | 'nb.selfcare') =>
  id === 'nb.books'
    ? disconnectBooks()
    : id === 'nb.selfcare'
      ? disconnectSelfcare()
      : disconnectSound();
/** Estado del árbol administrado, distinto del cache de descarga. */
export type Installation =
  { state: 'absent' } | { state: 'installed' | 'corrupt'; version: string; artifactId: string };
/** Oferta, instalación y trabajo propio de una tarjeta de aplicación. */
export interface DistributionView {
  offer: { artifactId: string; version: string; bytes: number } | null;
  prepared: DistributionView['offer'];
  installation: Installation | null;
  package: { state: 'absent' | 'partial' | 'ready' | 'corrupt'; bytes?: number } | null;
  busy: boolean;
  job: {
    targetApp: AppId | 'nb.hub';
    kind: 'prepare' | 'install' | 'uninstall' | 'discard' | 'catalog' | 'hub' | 'shutdown';
    progress: { bytes: number; total: number } | null;
  } | null;
  updateAvailable: boolean;
  metadataSupported: boolean;
  metadata: {
    version: string;
    issuedAt: number;
    expiresAt: number;
    checkedAt: number;
    fresh: boolean;
  } | null;
}
/** Consulta progreso y evidencia local sin iniciar una descarga. */
export const distributionStatus = (targetApp: AppId = 'nb.sound') =>
  invoke<DistributionView>('distribution_status', { targetApp });
/** Prepara el artefacto aceptado de la app indicada manteniendo su identidad. */
export const prepareSound = (artifactId?: string, targetApp: AppId = 'nb.sound') =>
  invoke<void>('prepare_sound', { consent: true, artifactId, targetApp });
/** Consulta de red explícita del catálogo firmado de una app conocida. */
export const checkSoundUpdates = (targetApp: AppId = 'nb.sound') =>
  invoke<void>('check_sound_updates', { consent: true, targetApp });
/** Retira la referencia de preparación obsoleta de la app indicada. */
export const resetSoundPreparation = (targetApp: AppId = 'nb.sound') =>
  invoke<void>('reset_sound_preparation', { consent: true, targetApp });
/** Solicita pausa cooperativa conservando los bytes del parcial. */
export const pauseSound = (targetApp?: AppId) => invoke<boolean>('pause_sound', { targetApp });
/** Retira solo el contenido del hash indicado del cache propio. */
export const discardSoundPackage = (artifactId?: string, targetApp: AppId = 'nb.sound') =>
  invoke<void>('discard_sound_package', { consent: true, artifactId, targetApp });
/** Solicita instalación administrada del paquete autenticado seleccionado. */
export const installSound = (artifactId?: string, targetApp: AppId = 'nb.sound') =>
  invoke<void>('install_sound', { consent: true, artifactId, targetApp });
/** Retira binarios administrados conservando datos de usuario. */
export const uninstallSound = (targetApp: AppId = 'nb.sound') =>
  invoke<void>('uninstall_sound', { consent: true, targetApp });
/** Espera una revisión confirmada por la aplicación sin inferir cambios por timeout. */
export const observeFrequency = (
  after: Revision,
  appId: 'nb.sound' | 'nb.books' | 'nb.selfcare' = 'nb.sound'
) => invoke<Frequency | null>('observe_frequency', { appId, after });
/** Consulta la frecuencia al propietario a través del host autorizado. */
export const readFrequency = (appId: 'nb.sound' | 'nb.books' | 'nb.selfcare' = 'nb.sound') =>
  invoke<Frequency>('read_frequency', { appId });
/** Envía comando y revisión esperada para comparación transaccional en el propietario. */
export const changeFrequency = (
  revision: Revision,
  days: number,
  appId: 'nb.sound' | 'nb.books' | 'nb.selfcare' = 'nb.sound'
) =>
  invoke<{ frequency: Frequency; conflict: boolean }>('change_frequency', {
    appId,
    revision,
    days
  });
/** Convierte códigos estables a texto visible sin reflejar entradas privadas. */
export function explain(error: unknown): string {
  const messages: Record<string, string> = {
    INVENTORY_CHANGED:
      'La lista de instalaciones cambió. Revisa la selección y vuelve a intentarlo.',
    UNAVAILABLE: 'La aplicación o su capacidad no está disponible.',
    INVALID_APP: 'Esta aplicación todavía no admite escritorio.',
    INVALID_INPUT: 'Selecciona un ejecutable válido para tu equipo.',
    START_FAILED: 'No se pudo abrir la aplicación. Revisa el archivo seleccionado.',
    ALREADY_RUNNING:
      'La instancia abierta no ofrece un enlace compatible. Actualiza la aplicación o ciérrala para iniciarla desde NB Hub.',
    LINK_FAILED:
      'No se pudo confirmar el enlace. Revisa que la aplicación esté actualizada y haya terminado de abrir. Puedes seguir usándola por separado.',
    HOST_FAILED: 'El servicio local no está disponible. Reinicia NB Hub para reconectar.',
    STORAGE_FAILED: 'No se pudo guardar la selección de aplicación.',
    NO_CONSENT: 'Esta operación necesita tu autorización.',
    AUTHORIZATION_REJECTED:
      'No se autorizó el enlace desde la aplicación. Puedes volver a solicitarlo.',
    AUTHORIZATION_REVOKED:
      'La aplicación revocó esta autorización. Abre Ajustes → NB Hub en esa aplicación y permite nuevas solicitudes para volver a conectar.',
    AUTHORIZATION_EXPIRED: 'La solicitud de conexión caducó. Puedes volver a intentarlo.',
    IDENTITY_UNAVAILABLE:
      'No se pudo acceder a la identidad local de NB Hub. Desbloquea el llavero del sistema y vuelve a intentarlo.',
    CANCELLED: 'Conexión cancelada.',
    PACKAGE_PREPARATION_INVALID:
      'No se pudo recuperar la descarga pendiente. Puedes descartarla e iniciar otra.',
    PACKAGE_METADATA_INVALID:
      'No se pudo verificar la información de actualización. Tu copia de NB Sound se conserva.',
    PACKAGE_METADATA_EXPIRED:
      'No se pudo obtener información vigente. Vuelve a comprobar las actualizaciones.',
    PACKAGE_METADATA_ROLLBACK:
      'La información recibida es anterior a la ya confirmada. Tu copia de NB Sound se conserva.',
    PACKAGE_METADATA_LIMIT:
      'No se pudo guardar el catálogo de actualizaciones. Tu copia de NB Sound se conserva.',
    PACKAGE_METADATA_UNSUPPORTED:
      'La consulta de actualizaciones todavía no está disponible en este equipo.',
    PACKAGE_CACHE_BUSY: 'Hay otra operación en curso. Espera a que termine.',
    PACKAGE_IO_FAILED:
      'No se pudo completar la operación en disco. Revisa el espacio disponible y vuelve a intentarlo.',
    PACKAGE_CACHE_UNSAFE: 'El almacenamiento de la aplicación no cumple los permisos necesarios.',
    PACKAGE_NETWORK_FAILED:
      'No se pudo completar la descarga. Puedes reanudarla cuando vuelva la conexión.',
    PACKAGE_HTTP_INVALID: 'El servidor no devolvió el paquete esperado. No se ha instalado nada.',
    PACKAGE_INTEGRITY_FAILED: 'El paquete está dañado o su firma no coincide. No se ha instalado.',
    PACKAGE_WORKER_FAILED:
      'No se pudo completar la operación. Revisa su estado antes de intentarlo de nuevo.',
    INSTALLATION_UNSUPPORTED:
      'Todavía no hay un paquete compatible para instalar desde NB Hub en este equipo.',
    INSTALLATION_IN_USE: 'Cierra NB Sound antes de actualizar o quitar su copia administrada.',
    INSTALLATION_RECORD_INVALID:
      'No se pudo verificar el registro de la instalación. No se han sustituido sus archivos.',
    INSTALLATION_DOWNGRADE_REJECTED:
      'Esta versión es anterior a la instalada. Volver de versión podría afectar a tus datos.',
    INSTALLATION_ARCHIVE_UNSAFE:
      'El contenido del paquete no es seguro para instalar. Se ha conservado la instalación anterior.'
  };
  return typeof error === 'string' && messages[error]
    ? messages[error]
    : 'No se pudo completar la acción. Inténtalo de nuevo.';
}

/** Aplica escala nativa del viewport dentro de los valores admitidos. */
export const setInterfaceScale = (percent: number) =>
  invoke<void>('set_interface_scale', { percent });

/** Fase real del actualizador propio; un candidato no implica instalación completada. */
export interface HubUpdateStatus {
  currentVersion: string;
  supported: boolean;
  phase: string;
  version: string | null;
  bytes: number;
  total: number | null;
}
/** Consulta el candidato local sin tráfico de red implícito. */
export const hubUpdateStatus = () => invoke<HubUpdateStatus>('hub_update_status');
/** Busca un manifiesto firmado por la autoridad del Hub. */
export const checkHubUpdate = () => invoke<HubUpdateStatus>('check_hub_update', { consent: true });
/** Descarga el candidato autenticado bajo exclusión de trabajos. */
export const prepareHubUpdate = () =>
  invoke<HubUpdateStatus>('prepare_hub_update', { consent: true });
/** Abre el diálogo nativo para seleccionar evidencia editorial local. */
export const chooseHubUpdate = () => invoke<HubUpdateStatus | null>('choose_hub_update');
/** Solicita cierre del host antes del reemplazo por el instalador nativo. */
export const installHubUpdate = () => invoke<void>('install_hub_update', { consent: true });
