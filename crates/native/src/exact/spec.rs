use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ume_engine::loader::local_size;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MugenFile {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MugenSpec {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub info: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "mugenVersion",
        skip_serializing_if = "Option::is_none"
    )]
    pub mugen_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub localcoord: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stature: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stcommon: Option<MugenFile>,
    pub cns: MugenFile,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub st: Vec<MugenFile>,
    pub cmd: MugenFile,
    pub anims: BTreeMap<i32, ExactAnim>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub constants: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<String>,
    #[serde(default, skip_serializing_if = "AddedArt::is_empty")]
    pub added: AddedArt,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AddedArt {
    #[serde(default)]
    pub anims: Vec<i32>,
    #[serde(default)]
    pub sprites: Vec<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palettes: Vec<usize>,
}

impl MugenSpec {
    pub fn drawing_size(&self) -> Option<String> {
        let Some(scale) = self.scale.filter(|scale| *scale > 0.0) else {
            return self.localcoord.clone();
        };
        let (width, height) = local_size(self.localcoord.as_deref());
        Some(format!("{},{}", width / scale, height / scale))
    }

    pub fn is_retired(&self, command: &str) -> bool {
        self.retired
            .iter()
            .any(|name| name.eq_ignore_ascii_case(command))
    }

    pub fn credit(&self, key: &str) -> Option<&str> {
        self.info
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim())
            .filter(|v| !v.is_empty())
    }
}

impl AddedArt {
    pub fn is_empty(&self) -> bool {
        self.anims.is_empty() && self.sprites.is_empty() && self.palettes.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExactAnim {
    #[serde(default, rename = "loop", skip_serializing_if = "is_zero")]
    pub loop_start: usize,
    pub frames: Vec<ExactFrame>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ExactFrame {
    pub g: i32,
    pub i: i32,
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub x: f32,
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub y: f32,
    pub t: i32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub flip: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub blend: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub angle: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clsn1: Vec<[f32; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clsn2: Vec<[f32; 4]>,
}

fn is_zero(v: &usize) -> bool {
    *v == 0
}

fn is_zero_f(v: &f32) -> bool {
    *v == 0.0 && v.is_sign_positive()
}
