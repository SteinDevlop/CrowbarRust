# Organización del repositorio

## Actual

```text
AGENTS.md  CLAUDE.md  README.md
docs/
ProyectosBase_Legacy/     # Crowbar original, solo lectura
```

## Objetivo

```text
Cargo.toml                # workspace; versiones en [workspace.dependencies]
rust-toolchain.toml
deny.toml
.github/workflows/ci.yml  # Linux y Windows
crates/
  cr-domain/              # modelo puro
  cr-app/                 # casos de uso y puertos
  cr-mdl/                 # lectura MDL/VVD/VTX/PHY/ANI por familia
  cr-export/              # QC, SMD, VTA, VRD, QCI, DMX
  cr-package/             # VPK, GMA, APK
  cr-texture/             # VTF, VMT, BMP, conversión
  cr-game/                # KeyValues, gameinfo, Steam, rutas de búsqueda
  cr-tools/               # procesos externos; nativo y Proton
  cr-workshop/            # descarga y cliente de publicación
  cr-steam-ipc/           # mensajes entre app y auxiliar
  cr-platform/            # archivos, directorios, TOML
apps/
  cr-cli/                 # binario de consola
  cr-gui/                 # binario de escritorio
  cr-steam-helper/        # auxiliar de publicación
tests/fixtures/           # solo archivos propios o de licencia libre
docs/
ProyectosBase_Legacy/
```

El prefijo `cr-` es neutro para que un cambio de nombre del producto (Q-01) no obligue a renombrar crates.

## Dentro de un crate

```text
src/
  lib.rs        # API pública y reexportaciones
  error.rs      # tipo de error del crate
  <concepto>.rs # un concepto por archivo; `<concepto>/` si crece
tests/          # tests de integración y de contrato
```

`cr-mdl` se organiza por familia, con lo común en `common/`: `v06`, `v10`, `v2531`, `v27_31`, `v32`, `v35_36`, `v37`, `v44_49` (incluye 54–56, 58, 59), `v52`, `v53`.

## Dónde va un cambio nuevo

| Quiero añadir… | Va en… |
|---|---|
| Un concepto del modelo | `cr-domain` |
| Una acción del usuario | caso de uso en `cr-app`, luego `apps/` |
| Una versión MDL | `cr-mdl`, y registrarla en `apps/` |
| Un formato de salida | `cr-export` |
| Un formato de paquete | `cr-package` |
| Código específico de un SO | `cr-platform` o `cr-tools` |
