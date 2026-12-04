# ADR-009: renovar enlaces solo desde el supervisor autorizado

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: implementación en validación.

## Contexto y decisión

Host y propietario tenían límites independientes de 900 segundos. Renovar únicamente
la autorización del consumidor no mantiene disponible la capacidad de Sound.

El canal administrativo añade `renew(grant_id)`. Solo extiende una concesión vigente:
conserva credencial, principal y permisos; no recrea IDs revocados o caducados. Cada
operación sigue comprobando la política. No se habilita renovación desde el socket de clientes.

El puerto propietario acepta `hello` 2 como anuncio de renovación; `hello` 1 mantiene
compatibilidad. El supervisor puede enviar frames `{"method":"renew"}` por la misma
tubería privada del bootstrap. Cada frame completo extiende el plazo 900 segundos.
EOF, control inválido o falta de renovación cierran el puerto y sus sesiones, sin cerrar
Sound. Los frames parciales no reinician el plazo.

Un temporizador Rust de Hub comprueba el proceso hijo cada minuto y renueva ambos
extremos a mitad de vigencia, incluso sin sondeo del frontend. Confirma además una lectura
del propietario después de renovar. Un fallo retira el registro y los
permisos; si el canal administrativo es incierto, elimina el host. No repite escrituras.
Tras suspensión que agote el plazo se requiere conectar de nuevo.

## Alternativas y consecuencias

- Eliminar la caducidad deja credenciales utilizables hasta el cierre del proceso: rechazado.
- Permitir renovación con la credencial del consumidor amplía su autoridad: rechazado.
- Renovar solo el host no resuelve la expiración del puerto propietario: rechazado.
- Reiniciar Sound para renovar interrumpe su autonomía: rechazado.

Las versiones antiguas se negocian con `hello` 1 y conservan su límite de 15 minutos.
No reciben controles nuevos. La biblioteca canónica se exporta a Sound con su sello y
requiere una nueva release; no se modifica a mano el bundle anterior.

La adhesión a una instancia independiente y la confianza persistente se deciden en ADR-013.
