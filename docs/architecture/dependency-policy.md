# Política de dependencias

> **Estado:** Aplicable.

Fija versiones resueltas en ambos Cargo.lock y pnpm-lock.yaml. Antes de añadir una biblioteca,
comprueba API real, licencia, mantenimiento y separación de responsabilidades. El SDK exportado
no debe adquirir HTTP, llavero o motores de apps por necesitar DTO nuevos.

Los avisos incluyen textos completos y procedencia revisada de excepciones; faltar un texto
hace fallar el generador. No copies implementaciones propietarias por conveniencia. Catálogos y
paquetes conservan identidad y firmas, incluso cuando el upstream republica bytes.
[Licencias](../../THIRD-PARTY-NOTICES.md) y [cadena de suministro](../audit/supply-chain.md).
