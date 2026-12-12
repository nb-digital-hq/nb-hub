# Modelos compartidos

> **Estado:** Implementado.

La autoridad editorial aceptada firma el catálogo. El almacén por usuario conserva bytes con
firma, hash y tamaño, y entrega referencias autorizadas bajo lease. La lista evita recalcular
hashes grandes; verificar o resolver sí autentica el contenido. La app valida formato/runtime.

El [contrato v1](contracts/modelos-ia.md) fija requisitos por app, alternativa local y retirada segura. Las pruebas usan un fixture
firmado claramente identificado; no es una publicación oficial de modelos ni una prueba de
inferencia.
