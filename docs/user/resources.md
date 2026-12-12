# Recursos compartidos

> **Estado:** Implementado.

Modelos conserva una sola copia por usuario y exige catálogo firmado con clave editorial
aceptada. Descarga y pausa muestran bytes reales. Tras reiniciar, verificar el archivo es distinto
de volver a descargarlo. Disponibilidad no certifica compatibilidad ni inferencia de un runtime.

La Llave Soberana genera 12/24 palabras BIP-39. Confirma y guarda la frase fuera del equipo;
puedes custodiarla opcionalmente en el llavero. Crear .nbbackup consume una exportación elegida,
no una base descubierta de otra app. Restaurar produce un archivo nuevo verificado, no una
importación automática propietaria. Retirar custodia exige confirmar que conservas la frase.

NB Cloud y NB Turbo permiten guardar un token, estimar y dejar trabajos en cola local; la
versión 1.0 no incluye sus conectores remotos. Guardar un token no autentica un servidor ni
demuestra saldo.
