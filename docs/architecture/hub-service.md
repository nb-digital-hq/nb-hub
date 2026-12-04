# Supervisor y servicio residente

> **Estado:** Implementado.

El escritorio inicia su servicio vecino y conserva el canal administrativo. Un consumidor que
cierra no termina el host. La bandeja abre, enfoca y solicita salida ordenada; sin bandeja,
cerrar termina la aplicación. No se instala inicio automático del sistema.

El [contrato residente](contracts/residencia.md) define exclusión, ventana prescindible y
recuperación. Las pruebas distinguen procesos, RSS y CPU medidos de los presupuestos. Los
trabajos de modelos y respaldos se cancelan al salir y no bloquean la red.
