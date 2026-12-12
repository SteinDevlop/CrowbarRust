# Principios: SOLID en Rust

Rust no tiene herencia: SOLID se aplica con **crates, traits y composición**.

El legacy muestra el coste de no hacerlo: `SourceModel49` hereda de `SourceModel37`, hay lectores y escritores QC/SMD casi completos copiados por versión, y gran parte de las ~190 000 líneas vive en `Core/GameModel/`.

## P-S — Responsabilidad única

Cada crate y cada tipo tiene una sola razón para cambiar.

| Responsabilidad | Vive en | No hace |
|---|---|---|
| Leer bytes de MDL/VVD/VTX/PHY/ANI | `cr-mdl` | Escribir QC o SMD |
| Representar un modelo | `cr-domain` | I/O |
| Serializar a QC/SMD/VRD/DMX | `cr-export` | Leer binarios |
| Orquestar un caso de uso | `cr-app` | Conocer formatos, rutas del SO o la interfaz |
| Mostrar y recoger datos | `apps/` | Lógica de negocio |

Señal de violación: el nombre necesita «y», o un cambio de interfaz obliga a tocar un parser.

## P-O — Abierto/cerrado

Una versión MDL, un formato de paquete o un formato de salida nuevos se añaden con **una implementación y su registro**, sin editar los casos de uso.

```rust
# pub struct ModelFiles;
# pub struct Model;
# #[derive(Debug)] pub struct DecodeError;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MdlVersion(pub u32);

pub trait ModelDecoder: Send + Sync {
    fn versions(&self) -> &[MdlVersion];
    fn decode(&self, files: &ModelFiles) -> Result<Model, DecodeError>;

    fn supports(&self, version: MdlVersion) -> bool {
        self.versions().contains(&version)
    }
}

pub struct DecoderRegistry {
    decoders: Vec<Box<dyn ModelDecoder>>,
}

impl DecoderRegistry {
    pub fn new(decoders: Vec<Box<dyn ModelDecoder>>) -> Self {
        Self { decoders }
    }

    pub fn find(&self, version: MdlVersion) -> Option<&dyn ModelDecoder> {
        self.decoders.iter().find(|d| d.supports(version)).map(|d| d.as_ref())
    }
}
```

`MdlVersion` es un newtype y no un `enum` para que soportar otra versión no modifique el dominio.

Las diferencias entre versiones cercanas se expresan como **estrategias o tablas de layout** compartidas, no como copias del lector.

Usa `enum` con `match` exhaustivo cuando el conjunto es cerrado y quieres que el compilador obligue a tratar cada caso.

## P-L — Sustitución de Liskov

Toda implementación de un puerto cumple el mismo contrato.

- Los errores se devuelven con el tipo del puerto; nunca `panic!`, `todo!` ni `unimplemented!`.
- Lo no soportado se declara antes (`supports`) o se devuelve como variante `Unsupported`.
- Las precondiciones no se endurecen en una implementación concreta.
- Cada puerto tiene una **suite de contrato** que ejecutan todas sus implementaciones.

## P-I — Segregación de interfaces

Traits pequeños, definidos por lo que necesita el consumidor.

```rust
# #[derive(Debug)] pub struct PackageError;
# pub struct RelPath;
# pub struct PackageEntry { pub path: RelPath }
pub trait PackageReader {
    fn entries(&self) -> Result<Vec<PackageEntry>, PackageError>;
    fn read(&self, path: &RelPath) -> Result<Vec<u8>, PackageError>;
}

pub trait PackageWriter {
    fn pack(&self, files: &[(RelPath, Vec<u8>)], out: &mut dyn std::io::Write) -> Result<(), PackageError>;
}
```

APK solo implementa `PackageReader`; no existe un `pack` que falle en ejecución.

## P-D — Inversión de dependencias

Los casos de uso declaran los puertos; los adaptadores los implementan; `apps/` los conecta.

```rust
# pub struct ToolCommand;
# #[derive(Debug)] pub struct ToolError;
pub trait ToolRunner {
    fn run(&self, command: &ToolCommand) -> Result<(), ToolError>;
}

pub struct CompileModel<R: ToolRunner> {
    runner: R,
}

impl<R: ToolRunner> CompileModel<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    pub fn execute(&self, studiomdl: &ToolCommand) -> Result<(), ToolError> {
        self.runner.run(studiomdl)
    }
}
```

En Linux se inyecta un runner de Proton y en Windows uno nativo; `CompileModel` no cambia.

Genéricos para una implementación conocida al compilar; `dyn Trait` cuando se elige en ejecución.

## Límite: no abstraer de más

Crea un trait solo si hay dos implementaciones reales, si aísla I/O o un proceso externo, o si un test necesita sustituirlo.

## Checklist de revisión

- [ ] ¿Cada tipo nuevo tiene una sola razón para cambiar?
- [ ] ¿Añadir un formato o versión evita editar casos de uso?
- [ ] ¿La implementación pasa la suite de contrato del puerto?
- [ ] ¿El consumidor usa todos los métodos del trait que recibe?
- [ ] ¿Las dependencias apuntan hacia `cr-domain`?
