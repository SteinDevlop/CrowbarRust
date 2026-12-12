# Requisitos

Derivados de `directives.md`. Cada requisito tiene un ID estable para citarlo en commits, tests y código.
La columna **Legacy** indica de dónde portar; `nuevo` significa que no se identificó una función equivalente en Crowbar.

## No funcionales

| ID | Requisito | Cómo se cumple |
|---|---|---|
| NF-01 | Principios SOLID | `principios.md` |
| NF-02 | Ligero: sin Docker ni aplicaciones pesadas | Binarios nativos; sin webview ni servicios |
| NF-03 | Almacenamiento básico | Archivos TOML; sin base de datos |
| NF-04 | Linux y Windows | CI en ambos; sin APIs de un solo SO fuera de `cr-platform` y `cr-tools` |

## Funcionales

| ID | Requisito | Crate principal | Legacy (`Crowbar/Core/…`) | Fase |
|---|---|---|---|---|
| F-01 | Informar las versiones MDL que descompila | `cr-mdl` | `GameModel/- Base/SourceModel.vb` | 1 |
| F-02 | Descompilar un MDL | `cr-mdl`, `cr-export` | `Decompiler/`, `GameModel/` | 1 |
| F-03 | Descompilar una carpeta completa | `cr-app` | `Decompiler/Decompiler.vb` | 2 |
| F-04 | Descompilar desde dentro de VPK o GMA | `cr-app`, `cr-package` | `GamePackage/`, `Unpacker/` | 2 |
| F-05 | Salida QC, SMD, LODs, colisión, animaciones, IK, flexes, ojos | `cr-export` | `GameModel/SourceModel*/` | 1 |
| F-06 | Jigglebones, `.vrd`, opciones de huesos y attachments | `cr-export` | `SourceQcFile*.vb`, `SourceVrdFile49.vb` | 1 |
| F-07 | `$bonecontroller` y huesos axisinterp | `cr-export` | `SourceQcFile*.vb`, `SourceVrdFile49.vb` | 1 |
| F-08 | Compilar con `studiomdl` | `cr-tools` | `Compiler/` | 3 |
| F-09 | Abrir en HLMV o Hammer; arrancar el juego | `cr-tools` | `Viewer/`, `MappingTool/`, `GameSetup/` | 3 |
| F-10 | Ejecutar las herramientas del juego con Proton (Linux) | `cr-tools` | nuevo | 3 |
| F-11 | Empaquetar VPK y GMA | `cr-package` | `Packer/` (usa `vpk.exe` / `gmad.exe`) | 4 |
| F-12 | Desempaquetar | `cr-package` | `GamePackage/`, `Unpacker/` | 2 |
| F-13 | Publicar en Workshop | `cr-workshop`, `cr-steam-helper` | `Steam/`, `CrowbarSteamPipe/` | 6 |
| F-14 | Descargar de Workshop | `cr-workshop` | `Widgets/Main Tabs/DownloadUserControl.vb` | 6 |
| F-15 | Revisión del modelo: checksums, materiales, texturas | `cr-app`, `cr-texture` | parcial (aviso de checksum PHY) | 4 |
| F-16 | Orden de rutas de búsqueda y todas las copias de un archivo | `cr-game` | nuevo (base: `GameSetup/`) | 4 |
| F-17 | Vista previa VTF | `cr-texture`, `cr-gui` | nuevo | 4–5 |
| F-18 | Inspector MDL | `cr-app`, `cr-cli`, `cr-gui` | nuevo | 4–5 |
| F-19 | Línea de comandos | `cr-cli` | nuevo | 1 |
| F-20 | Descompilar MDL a DMX | `cr-export` | nuevo | 7 |
| F-21 | Modo oscuro | `cr-gui` | nuevo | 5 |
| F-22 | Conversión automática de imágenes que no cumplan los criterios | `cr-texture` | nuevo (criterios: Q-03) | 7 |

Las fases se describen en `migracion.md`.

## Autorigger (A-01): documentado, sin código ejecutable

Lectura adoptada de la directiva (ver Q-02): se especifica y la interfaz muestra la sección como **no disponible**. No se crea crate, trait ni lógica.

**Categorías:** personajes, armas y objetos misceláneos.

**Entrada:** un modelo que cumpla condiciones de proporciones y posición (umbrales por definir).

**Flujo previsto:**

1. Validar proporciones y posición; rechazar el modelo si no cumple.
2. Corregir, autoriggear y asignar pesos.
3. Previsualizar el modelo en una ventana con animaciones de prueba.
4. El usuario elige entre descargar el `.blend` o continuar.
5. Si continúa: pedir la ubicación de las texturas.
6. Pedir las propiedades de material del superviviente.
7. Mostrar un checklist contra errores de polígonos.
8. Si acepta todo, exportar a `.mdl`.
