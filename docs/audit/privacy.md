# Auditoría de privacidad

> **Estado:** Implementado.

Los secretos usan wrappers redaccionados y memoria borrable en Rust; su custodia es opcional
en namespaces propios del llavero. La UI oculta frases al confirmar/cerrar y no las persiste en
preferencias. La memoria administrada del webview no promete borrado físico certificable.

La detección consulta ubicaciones públicas; los respaldos consumen exportaciones explícitas.
Cloud/Turbo no envían datos. Mesh requiere activación y ámbitos consentidos. Los límites frente
a procesos del mismo usuario y sistema comprometido se explican en [amenazas](threat-model.md).
Las pruebas de NB Mesh y de recursos compartidos registran
custodia y limpieza reales. [Política pública](../../PRIVACY.md).
