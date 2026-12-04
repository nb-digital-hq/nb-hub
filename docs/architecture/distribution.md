# Distribución autenticada

> **Estado:** Implementado.

Catálogo, bytes descargados y árbol instalado son capas diferentes. Una identidad republicada
con otro contenido se rechaza; no se reemplaza la preparación que el usuario ya aceptó.

Contratos propietarios: [paquetes](contracts/distribucion.md), [catálogo remoto](contracts/catalogo-remoto.md),
[instalaciones](contracts/instalaciones.md), [publicación Hub](contracts/distribucion-hub.md)
y [actualización propia](contracts/autoactualizacion-hub.md). Las claves editoriales no
autorizan apps distintas. Publicar una release y comprobar un consumidor empaquetado requieren
evidencia adicional al build de fuentes; consulta las [actas](../audit/README.md).
