/** Acota el porcentaje para no mostrar progreso superior al total autenticado. */
export function modelPercent(downloaded: number, total: number): number {
  return total > 0 ? Math.min(100, Math.max(0, Math.floor((downloaded / total) * 100))) : 0;
}
/** Presenta MB decimales con el idioma elegido sin alterar los bytes del contrato. */
export function formatBytes(n: number, locale = 'es'): string {
  return new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(n / 1_000_000) + ' MB';
}
/** Valida solo sintaxis local; no autentica una cuenta remota ni consulta saldo. */
export function tokenFormat(token: string): boolean {
  return /^\d{16}$/.test(token) && token !== '0000000000000000';
}
/** Explica códigos estables sin insertar entradas privadas en la interfaz. */
export function infrastructureError(code: unknown): string {
  const c = String(code);
  if (c.includes('REMOTE_NOT_CONFIGURED')) return 'Los servicios remotos aún no están conectados.';
  if (c.includes('MNEMONIC'))
    return 'La frase no es una Llave Soberana BIP-39 válida de 12 o 24 palabras.';
  if (c.includes('AUTHENTICATION'))
    return 'No se pudo autenticar el respaldo: revisa la llave y la integridad del archivo.';
  if (c.includes('CONFIRMATION')) return 'La frase de confirmación no coincide.';
  if (c.includes('SIGNATURE')) return 'La firma o la clave editorial del catálogo no son válidas.';
  if (c.includes('IDENTITY_CHANGED'))
    return 'Se rechazó un cambio de identidad del catálogo o de un modelo.';
  if (c.includes('SPACE')) return 'No hay suficiente espacio libre para el modelo.';
  if (c.includes('BUSY')) return 'El recurso está en uso. Espera antes de retirarlo.';
  if (c.includes('TOKEN'))
    return 'El token debe contener 16 dígitos; su validez remota no se comprueba en esta versión.';
  if (c.includes('EXISTS')) return 'El destino ya existe. Elige un archivo nuevo.';
  if (c.includes('KEY_ALREADY_STORED'))
    return 'Retira primero la custodia existente antes de configurar otra llave.';
  if (c.includes('KEYRING')) return 'No se pudo acceder al llavero nativo.';
  return 'No se pudo completar la operación. Revisa el archivo y vuelve a intentarlo.';
}
