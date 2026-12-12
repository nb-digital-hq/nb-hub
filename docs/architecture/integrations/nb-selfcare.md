# Integración de NB SelfCare

> **Estado:** Aplicable.

Integración de distribución y enlace implementada y comprobada en Linux con la release
publicada de NB SelfCare.

SelfCare se incorpora como `nb.selfcare`, repositorio `nb-digital-hq/nb-selfcare`, con su propia clave minisign
fijada en `distribution/selfcare.pub`. El registro admite el catálogo esquema 1 con cuatro formatos Linux x86_64.
El tar `NB.SelfCare_<versión>_amd64.tar.gz` declara `selfcare_linux_v1`: raíz `usr/`, ejecutable
`bin/nb-selfcare`, recursos legales y entrada de escritorio (`nb-selfcare.desktop` o `NB SelfCare.desktop`). No incluye motores ni ejecutables auxiliares.

La tarjeta permite detección y apertura, y consume las mismas operaciones por propietario de Books y Sound.
El catálogo incorporado fija los cuatro artefactos Linux de la release `v1.0.0` (tar administrado, AppImage, deb y
rpm) con su tamaño, SHA-256 y firma minisign, tal como los publica el `hub-catalog.json` firmado de la release.
Buscar actualizaciones es una operación explícita; abrir Hub no descarga el catálogo.

SelfCare comprueba la marca `.nb-hub-managed` junto al ejecutable canónico antes de buscar o instalar una
actualización independiente. Ajustes informa que Hub administra esta copia. Retirar los binarios conserva
SQLite, preferencias y copias personales en las rutas propias de la aplicación.

No se registra una capacidad de salud en el host, ni se da acceso a registros, tratamientos o diarios.
La integración de distribución no presupone consentimiento para compartir esos datos. Las bibliotecas y reglas
de dominio permanecen en SelfCare, que funciona sin Hub. El contrato no cambia SelfCare Mobile ni añade Mesh.

## Validación

Las pruebas del gestor comprueban separación por propietario, marca, recursos y desinstalación sin tocar datos.
La prueba opcional `selfcare_con_firma_editorial_real_pasa_por_el_gestor` usa un candidato local con catálogo y
paquetes firmados, indicado por `NB_SELFCARE_CANDIDATE_DIR`. No descarga ni publica artefactos.
El candidato firmado pasó verificación e instalación reales. La ventana comprobó detección, apertura con su
botón y retirada confirmada conservando SQLite. `scripts/selfcare-qa.mjs` exige proceso y almacenes de QA
aislados; `--uninstall` solo retira esa copia temporal. En Windows y macOS la instalación la hace el
sistema operativo con el paquete publicado.

En una copia administrada, NB SelfCare muestra la marca de NB Hub, explica quién la actualiza y rechaza sus
dos comandos de actualización propios antes de consultar la red; sin la marca recupera su actualizador.
`nbctl link-check <ejecutable> nb.selfcare` recorre el enlace completo con datos temporales.

## Enlace local y capacidad compartida

NB SelfCare anuncia `nb.selfcare` en el enlace local de la suite con un único recurso: `backup.frequency` /
`schedule`, la frecuencia de su copia automática (0, 1, 7 o 30 días). Hub lo consulta, cambia y observa con
revisiones, igual que en NB Sound y NB Books, después del consentimiento que la persona da en la ventana de
SelfCare (Ajustes → NB Hub permite revocarlo). Nunca hay acceso a registros de salud, y NB Cloud y NB Turbo
no forman parte del registro de SelfCare. En QA aislada, `NB_HUB_QA_DIR` se pasa como `NB_SELFCARE_TEST_DIR`.

## Autoinicio

El autoinicio queda limitado a copias independientes: en una copia administrada SelfCare no lo ofrece, porque
cada actualización cambia la ubicación del ejecutable. Hub no escribe en la configuración privada de
SelfCare.
