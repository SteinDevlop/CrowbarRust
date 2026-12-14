# Arquitectura

Arquitectura hexagonal (puertos y adaptadores) sobre un workspace de Cargo.

## Capas

```mermaid
flowchart TD
    apps["apps/: cr-cli, cr-gui (composición)"]
    adapters["adaptadores: cr-mdl, cr-export, cr-package, cr-texture,<br/>cr-game, cr-tools, cr-workshop, cr-platform"]
    app["cr-app: casos de uso y puertos"]
    domain["cr-domain: modelo puro"]
    apps --> adapters
    apps --> app
    adapters --> app
    adapters --> domain
    app --> domain
```

Las flechas significan «depende de».

| Desde | Puede depender de |
|---|---|
| `cr-domain` | ningún crate del workspace |
| `cr-app` | `cr-domain` |
| adaptadores | `cr-app`, `cr-domain` |
| `apps/cr-cli`, `apps/cr-gui` | todo lo anterior |
| `cr-workshop`, `cr-steam-helper` | además, `cr-steam-ipc` (solo tipos y traits de protocolo; sin implementación concreta de Steam) |

Estas reglas se comprobarán en CI a partir de `cargo metadata`.

## Puertos principales (definidos en `cr-app`)

| Puerto | Función | Implementa |
|---|---|---|
| `ModelDecoder` | Binarios → `Model` | `cr-mdl` |
| `ModelExporter` | `Model` → archivos de texto (QC, SMD, VTA, VRD, DMX) | `cr-export` |
| `PackageReader` / `PackageWriter` | VPK, GMA, APK | `cr-package` |
| `TextureDecoder` / `ImageConverter` | VTF, BMP, conversión | `cr-texture` |
| `GameLocator` | Bibliotecas de Steam, `gameinfo.txt`, rutas de búsqueda | `cr-game` |
| `ToolRunner` | `studiomdl`, HLMV, Hammer, juego | `cr-tools` (nativo, Proton) |
| `WorkshopDownloader` / `WorkshopPublisher` | Workshop | `cr-workshop` |
| `ModelSource` | Leer un modelo y sus archivos | `cr-platform`, `PackageSource` |
| `FileStore` / `SettingsStore` | Escritura y configuración | `cr-platform` |
| `ProgressSink` | Progreso y avisos | `apps/` |

## Flujo: descompilar (F-02, F-04)

```mermaid
sequenceDiagram
    participant UI as cli / gui
    participant UC as DecompileModel
    participant FS as ModelSource
    participant D as ModelDecoder
    participant E as ModelExporter
    UI->>UC: origen, destino, opciones
    UC->>FS: leer MDL y archivos asociados
    UC->>D: decode(files)
    D-->>UC: Model
    UC->>E: export(model, opciones)
    E-->>UC: archivos generados
    UC->>FS: escribir con FileStore
    UC-->>UI: informe y avisos
```

El origen (disco, VPK o GMA) queda detrás de un puerto, así que carpeta y paquete reutilizan el mismo caso de uso. La escritura va siempre a `FileStore`.

## Concurrencia y cancelación

- Sin runtime async: el trabajo es CPU y archivos. Lotes con `rayon`.
- La interfaz ejecuta los casos de uso en un hilo aparte y recibe eventos por canal.
- Los lotes permiten cancelar y omitir el modelo actual, como el legacy.
- Un modelo que falla se registra y el lote continúa.

## Workshop

La publicación usa la API de Steam en un **proceso auxiliar** (`cr-steam-helper`), como `CrowbarSteamPipe` en el legacy: aísla la biblioteca de Steam y el AppID del proceso principal. Comunicación por `stdin`/`stdout` con JSON por líneas, portable entre Linux y Windows.

La descarga consulta por HTTPS la API web `ISteamRemoteStorage/GetPublishedFileDetails`.
