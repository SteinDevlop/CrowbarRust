//! cr-domain::model — representación pura de un modelo descompilado.

use crate::ids::*;
use crate::math::{Vec2, Vec3};

/// Modelo completo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Model {
    pub name: String,
    pub version: MdlVersion,
    pub checksum: Checksum,
    pub bones: Vec<Bone>,
    pub materials: Vec<String>,
    pub material_dirs: Vec<String>,
    pub skin_families: Vec<Vec<usize>>,
    pub body_parts: Vec<BodyPart>,
    pub animations: Vec<Animation>,
    pub sequences: Vec<Sequence>,
    pub attachments: Vec<Attachment>,
    pub hitbox_sets: Vec<HitboxSet>,
    pub bone_controllers: Vec<BoneController>,
    pub ik_chains: Vec<IkChain>,
    pub flexes: Vec<Flex>,
    pub eyeballs: Vec<Eyeball>,
    pub collision: Option<Collision>,
    pub static_prop: bool,
}

/// Hueso del esqueleto.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<BoneIndex>,
    pub position: Vec3, // euler XYZ, rad
    pub rotation: Vec3,
    pub surface_prop: String,
    pub procedural: Option<ProceduralRule>,
}

/// Regla procedural de un hueso.
#[derive(Debug, Clone, PartialEq)]
pub enum ProceduralRule {
    AxisInterp {
        control: BoneIndex,
        axis: u8,
        positions: [Vec3; 6],
        rotations: [Vec3; 6],
    },
    QuatInterp {
        control: BoneIndex,
        triggers: Vec<QuatTrigger>,
    },
    Jiggle(JiggleParams),
}

/// Disparador de interpoliación cuaternión.
#[derive(Debug, Clone, PartialEq)]
pub struct QuatTrigger {
    pub tolerance: f32,
    pub trigger: Vec3,
    pub position: Vec3,
    pub rotation: Vec3,
}

/// Parámetros de jigglebone.
#[derive(Debug, Clone, PartialEq)]
pub struct JiggleParams {
    pub flags: u32,
    pub length: f32,
    pub tip_mass: f32,
    pub values: Vec<(&'static str, f32)>,
}

/// Parte del cuerpo (body part).
#[derive(Debug, Clone, PartialEq)]
pub struct BodyPart {
    pub name: String,
    pub models: Vec<BodyModel>,
}

/// Modelo de una parte del cuerpo.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyModel {
    pub name: String,
    pub lods: Vec<Lod>,
}

/// Nivel de detalle.
#[derive(Debug, Clone, PartialEq)]
pub struct Lod {
    pub switch_point: f32,
    pub meshes: Vec<Mesh>,
}

/// Malla.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub material: usize,
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

/// Vértice.
#[derive(Debug, Clone, PartialEq)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub weights: Vec<Weight>,
}

/// Peso de hueso de un vértice.
#[derive(Debug, Clone, PartialEq)]
pub struct Weight {
    pub bone: BoneIndex,
    pub value: f32,
}

/// Animación.
#[derive(Debug, Clone, PartialEq)]
pub struct Animation {
    pub name: String,
    pub fps: f32,
    pub looping: bool,
    pub frames: Vec<Vec<BonePose>>,
}

/// Pose de un hueso en un frame.
#[derive(Debug, Clone, PartialEq)]
pub struct BonePose {
    pub position: Vec3,
    pub rotation: Vec3,
}

/// Secuencia de animación.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    pub name: String,
    pub activity: String,
    pub animations: Vec<usize>,
    pub events: Vec<Event>,
    pub fps: f32,
    pub looping: bool,
}

/// Evento de una secuencia.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub cycle: f32,
    pub id: i32,
    pub options: String,
}

/// Attachment.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    pub name: String,
    pub bone: BoneIndex,
    pub position: Vec3,
    pub rotation: Vec3,
}

/// Set de hitboxes.
#[derive(Debug, Clone, PartialEq)]
pub struct HitboxSet {
    pub name: String,
    pub boxes: Vec<Hitbox>,
}

/// Hitbox.
#[derive(Debug, Clone, PartialEq)]
pub struct Hitbox {
    pub bone: BoneIndex,
    pub group: i32,
    pub min: Vec3,
    pub max: Vec3,
}

/// Controlador de hueso ($bonecontroller).
#[derive(Debug, Clone, PartialEq)]
pub struct BoneController {
    pub bone: BoneIndex,
    pub motion: u32,
    pub start: f32,
    pub end: f32,
    pub input: i32,
}

/// Cadena IK.
#[derive(Debug, Clone, PartialEq)]
pub struct IkChain {
    pub name: String,
    pub links: Vec<BoneIndex>,
    pub knee_direction: Vec3,
}

/// Flex (animación facial).
#[derive(Debug, Clone, PartialEq)]
pub struct Flex {
    pub name: String,
    pub body_part: usize,
    pub vertices: Vec<FlexVertex>,
}

/// Vértice de flex.
#[derive(Debug, Clone, PartialEq)]
pub struct FlexVertex {
    pub index: u32,
    pub position_delta: Vec3,
    pub normal_delta: Vec3,
}

/// Globo ocular.
#[derive(Debug, Clone, PartialEq)]
pub struct Eyeball {
    pub name: String,
    pub bone: BoneIndex,
    pub origin: Vec3,
    pub radius: f32,
    pub material: usize,
}

/// Colisión.
#[derive(Debug, Clone, PartialEq)]
pub struct Collision {
    pub solids: Vec<Solid>,
    pub text: String,
}

/// Sólido de colisión.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid {
    pub bone: Option<BoneIndex>,
    pub mass: f32,
    pub hulls: Vec<Vec<[Vec3; 3]>>,
}
