# Tecnologías

Versiones consultadas en crates.io el 2026-12-12. La versión exacta la fijará `Cargo.lock`.

## Base

| Elemento | Elección |
|---|---|
| Lenguaje | Rust, edición 2024 |
| Toolchain / MSRV | 1.85 (verificar MSRV de `eframe` 0.38 antes de fijar) |
| Build | Cargo workspace |
| Objetivos | `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu` |
| Distribución | Binarios comprimidos; sin instalador obligatorio |
| Configuración | TOML en el directorio de usuario del SO |

## Dependencias propuestas

| Uso | Crate | Versión | Capa |
|---|---|---|---|
| Interfaz | `eframe` / `egui` | 0.38 | `cr-gui` |
| Diálogos de archivo | `rfd` | 0.18 | `cr-gui` |
| CLI | `clap` | 4.6 | `cr-cli` |
| Lectura binaria | `binrw` | 0.15 | `cr-mdl`, `cr-package` |
| Matemáticas | `glam` | 0.34 | `cr-mdl`, `cr-export` |
| Serialización | `serde`, `toml`, `serde_json` | 1, 1, 1 | `cr-platform`, IPC, Workshop |
| Errores | `thiserror`, `anyhow` | 2, 1 | ver `convenciones.md` |
| Logs | `tracing` | 0.1 | todas |
| Lotes en paralelo | `rayon` | 1 | `cr-app` |
| CRC32 | `crc32fast` | 1 | `cr-package` |
| Imágenes | `image` | 0.25 | `cr-texture` |
| DXT/BCn | `texpresso` | 2 | `cr-texture` |
| LZMA | `lzma-rs` | 0.3 | `cr-mdl`, `cr-package` |
| HTTP | `ureq` | 3 | `cr-workshop` |
| Steamworks | `steamworks` | 0.13 | `cr-steam-helper` |
| Tests | `insta`, `proptest`, `assert_cmd` | 1, 1, 2 | dev |
| Licencias y avisos | `cargo-deny` | 0.22 | CI |

`cr-domain` puede usar `glam`, `thiserror` y `serde`; nada que haga I/O.

## Herramientas externas (no se distribuyen)

`studiomdl`, HLMV, Hammer y el juego los aporta la instalación del usuario. En Linux se ejecutan con Proton (F-10). La publicación necesita el cliente de Steam abierto y la biblioteca redistribuible de Steamworks.

## Cómo añadir una dependencia

1. Comprobar que `std` o una dependencia actual no lo resuelven.
2. Debe funcionar en Linux y Windows.
3. Licencia permisiva (MIT, Apache-2.0, BSD, Zlib); otra requiere una decisión escrita.
4. Declararla en `[workspace.dependencies]` y añadirla a esta tabla.

## Descartado

| Opción | Motivo |
|---|---|
| Electron, Tauri | Webview o navegador; contra NF-02 |
| Base de datos (incl. SQLite) | No hay datos que lo justifiquen (NF-03) |
| Docker | Prohibido por la directiva |
| `tokio` | No hay concurrencia de red que lo requiera |
