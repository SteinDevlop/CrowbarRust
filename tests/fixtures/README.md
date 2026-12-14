# Fixtures de prueba

Este directorio contiene archivos de fixture utilizados por los tests del workspace CrowbarRust.

## Estructura

Los fixtures se organisan por propósito:

- `mdl/` — archivos MDL sintéticos para tests de unidad de `cr-mdl` y `cr-platform`.
- `vpk/` — paquetes VPK sintéticos para tests de `cr-package` y `cr-cli`.
- `gma/` — paquetes GMA sintéticos para tests de `cr-package`.
- `legacy/` — archivos de referencia del legacy (solo si `CR_CORPUS_DIR` apunta aquí).

## Uso

Los tests de unidad crean archivos sintéticos en memoria o en directorios temporales, por lo que normalmente no es necesario añadir archivos a este directorio.

Los tests de paridad del legacy (`apps/cr-cli/tests/parity.rs`) leen el directorio indicado por la variable de entorno `CR_CORPUS_DIR`. Si no está definida, esos tests se saltan automáticamente.

## Añadir un fixture nuevo

1. Coloque el archivo bajo la subcarpeta correspondiente.
2. Añada una entrada en este README describiendo su propósito.
3. Referéncelo desde el test que lo utilice.
