# Decisiones y preguntas abiertas

## Decisiones

Estado **propuesta** hasta que el propietario del repositorio las acepte.

| ID | Decisión | Motivo | Coste aceptado |
|---|---|---|---|
| D-01 | Workspace multi-crate con arquitectura hexagonal | El compilador hace cumplir las dependencias (NF-01) | Más estructura inicial |
| D-02 | GUI con `egui`/`eframe` | Nativa, ligera, un binario, modo oscuro incluido | Aspecto no nativo; accesibilidad por validar |
| D-03 | CLI antes que GUI | Valida el núcleo y permite tests de paridad | La GUI llega en fase 5 |
| D-04 | Publicación en un proceso auxiliar | Aísla Steam y el AppID | Protocolo que mantener |
| D-05 | Lectores y escritores VPK/GMA propios | El legacy depende de `vpk.exe` y `gmad.exe` | Verificar compatibilidad con los juegos |
| D-06 | TOML sin base de datos | NF-03 | — |
| D-07 | Sin async | Carga de CPU y disco | Revisar si crece el uso de red |

Para cambiar una decisión, añade una fila nueva que indique cuál sustituye; no borres la anterior.

## Preguntas abiertas

| ID | Pregunta | Suposición actual |
|---|---|---|
| Q-01 | El autor original pide otro nombre o un «Modified by». ¿Cómo se llamará el producto y quién figura? | «CrowbarRust» de forma provisional |
| Q-02 | «Secciones listas pero no desarrolladas en código ejecutable» para el autorigger: ¿solo documentación, o también pantallas sin lógica? | Especificación y sección de GUI marcada como no disponible |
| Q-03 | ¿Qué imágenes y qué «criterios de Crowbar» cubre el conversor (vista previa de Workshop, texturas BMP de GoldSrc, VTF)? | Se definirá antes de la fase 7 |
| Q-04 | El autorigger produce `.blend`: ¿se admite Blender como dependencia externa opcional, dado NF-02? | Sin decidir; no bloquea |
| Q-05 | El legacy usa LZHAM (`lzham_x86.dll`, 32 bits). ¿Se requiere para los paquetes de Titanfall? | Fuera de la fase 2 |
| Q-06 | El legacy publica con `SteamRemoteStorage` además de UGC. ¿Lo cubre el crate `steamworks`? | Verificar antes de la fase 6; si no, usar `steamworks-sys` en un crate aislado |
