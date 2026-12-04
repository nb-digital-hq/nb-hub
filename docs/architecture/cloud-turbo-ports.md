# Puertos Cloud y Turbo

> **Estado:** Implementado.

NB Hub implementa tipos, traits, custodia local de token, estimación y cola de pendientes. El único
implementador remoto está desconectado y rechaza enviar, recoger o cancelar trabajos remotos.
No hay saldos, precios ni servidores simulados.

[Contrato v1](contracts/cloud-turbo.md) distingue almacenamiento Zero-Knowledge y procesamiento
Zero-Retention, que no son garantías equivalentes. Conectar infraestructura exige
su evidencia y consentimiento específicos; no basta con guardar un token de formato válido.
