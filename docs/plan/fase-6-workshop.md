# Fase 6: Workshop Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** descargar ítems del Workshop y publicar o actualizar ítems propios.

**Architecture:** descarga por HTTPS en `cr-workshop`; publicación en el proceso `cr-steam-helper`, que habla JSON por líneas (`cr-steam-ipc`).

**Tech Stack:** `ureq` 3, `serde_json`, `steamworks` 0.13.

**Spec:** `docs/requisitos.md` (F-13, F-14). Legacy: `Crowbar/Core/Steam/`, `CrowbarSteamPipe/`, `DownloadUserControl.vb`.

## Global Constraints

Las de [README](README.md#restricciones-globales). Los tests no usan la red ni Steam.

## Review Focus

- El ítem no trae `file_url` (ítems UGC): se descarga a través de Steam en el auxiliar, o se explica que hace falta (T03, T04).
- Nombre de archivo remoto con `..`: saneado con `RelPath` (T03).
- Steam cerrado o sin la licencia del juego: mensaje claro (T04).
- El auxiliar muere a mitad de la subida: error, sin esperar indefinidamente (T04).
- Reintentar una publicación nueva no crea un ítem duplicado: conservar el ID devuelto aunque falle la subida (T04).

---

### P6-T01: Prueba de viabilidad de Steamworks (Q-06)

**Files:** `docs/decisiones.md`

- [ ] Comprobar qué llamadas de `CrowbarSteamPipe` (`SteamRemoteStorage.*` y `SteamUGC.*`) cubre `steamworks` 0.13 y qué juegos de `SteamAppInfos/` usan cada vía
- [ ] Registrar la decisión: `steamworks`, `steamworks-sys` en un crate aislado (actualizando R-05), o limitar a UGC
- [ ] Commit: `docs: decide steamworks coverage (F-13)`

### P6-T02: Contrato y protocolo

**Files:** `crates/cr-app/src/workshop.rs`, `crates/cr-steam-ipc/src/lib.rs`, `tests/`

**Interfaces — Produces:**

```rust
pub struct PublishedId(pub u64);
pub struct ItemDetails { pub id: PublishedId, pub title: String, pub file_name: String,
    pub file_url: Option<String>, pub app_id: u32 }
pub struct PublishRequest { pub id: Option<PublishedId>, pub app_id: u32, pub title: String,
    pub description: String, pub content: PathBuf, pub preview: Option<PathBuf>,
    pub tags: Vec<String>, pub visibility: u8, pub change_note: String }
pub enum WorkshopError { NotFound(PublishedId), Network(String), Steam(String) }
pub trait WorkshopDownloader {
    fn details(&self, id: PublishedId) -> Result<ItemDetails, WorkshopError>;
    fn download(&self, item: &ItemDetails) -> Result<Vec<u8>, WorkshopError>;
}
pub trait WorkshopPublisher {
    fn publish(&self, request: &PublishRequest, progress: &dyn ProgressSink) -> Result<PublishedId, WorkshopError>;
}
// cr-steam-ipc (serde, tag = "type", snake_case)
pub enum Request { Publish { .. }, Delete { app_id: u32, id: u64 }, Shutdown }
pub enum Response { Progress { done: u64, total: u64 }, Published { id: u64 }, Deleted, Error { message: String } }
```

`cr-steam-ipc` no depende de `cr-app`: define sus propios campos y `cr-workshop` convierte.

- [ ] Tests: `messages_roundtrip_as_single_lines` (descripción con saltos de línea); `unknown_type_is_error`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(workshop): add ports and helper protocol (F-13)`

### P6-T03: Descarga

**Files:** `crates/cr-workshop/src/download.rs`, `crates/cr-app/src/fetch.rs`, `apps/cr-cli/src/download.rs`, `tests/`

`POST https://api.steampowered.com/ISteamRemoteStorage/GetPublishedFileDetails/v1/` con `itemcount=1&publishedfileids[0]=<id>`. Acepta ID o URL `…filedetails/?id=<id>`. El transporte HTTP se inyecta.

- [ ] Tests con respuestas grabadas: `parses_details`; `missing_item_is_not_found`; `empty_file_url_is_none`; `extracts_id_from_url`; `sanitizes_remote_file_name`; `missing_file_url_explains_steam_is_required`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(workshop): download items (F-14)`

### P6-T04: Auxiliar de publicación

**Files:** `apps/cr-steam-helper/src/main.rs`, `crates/cr-workshop/src/publish.rs`, `apps/cr-cli/src/publish.rs`, `tests/`

**Interfaces — Consumes:** P6-T01, P6-T02. El auxiliar recibe el `app_id` por argumento y fija `SteamAppId`.

- [ ] Tests con un auxiliar falso: `relays_progress`; `helper_exit_becomes_error`; `keeps_new_id_when_upload_fails`; `idle_timeout_is_error`; `steam_not_running_is_reported`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Manual (H-03): publicar, actualizar y borrar un ítem de prueba privado
- [ ] Commit: `feat(workshop): publish through steam helper (F-13)`

### P6-T05: Pantallas

**Files:** `apps/cr-gui/src/screens/{download,publish}.rs`, `tests/`

Requiere fase 5. Las etiquetas por juego salen de datos TOML, no de una pantalla por juego como en el legacy.

- [ ] Tests: `publish_disabled_without_title_and_content`; `tags_load_per_app_id`; `delete_requires_confirmation`
- [ ] Run → FAIL · Implementar · Run → PASS
- [ ] Commit: `feat(gui): add workshop screens (F-13, F-14)`
