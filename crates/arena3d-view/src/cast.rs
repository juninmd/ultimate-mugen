use crate::cloth::Hem;
use glam::Vec3;
use std::rc::Rc;
use ume_model3d::{Bone, Figure, Image, Model, ModelError};
use ume_render::scene3d::{MeshVertex, Paint, Surface, MAX_JOINTS};
use ume_render::{Atlas, Rect};

const SHEET: u32 = 2048;
const WHITE: u32 = 4;

pub struct Sockets {
    pub blade: Option<(Bone, [Vec3; 2])>,
    pub hips: Option<Bone>,
    pub hems: Vec<Hem>,
}

pub struct Cast {
    pub surface: Rc<Surface>,
    pub bones: Vec<Bone>,
    pub sockets: Sockets,
}

struct Sheet {
    paint: Option<Paint>,
    spots: Vec<Option<Rect>>,
    white: Rect,
}

fn vec3(value: &serde_json::Value) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|i| {
        value[i].as_f64().unwrap_or_default() as f32
    }))
}

impl Sockets {
    fn read(model: &Model) -> Sockets {
        let extras = &model.extras;
        let bone = |name: &str| {
            extras[name]
                .as_u64()
                .and_then(|joint| model.joint(joint as usize))
        };
        let hems = extras["cloths"].as_array().into_iter().flatten();
        Sockets {
            blade: bone("hand")
                .filter(|_| extras["blade"].is_array())
                .map(|hand| (hand, [vec3(&extras["blade"][0]), vec3(&extras["blade"][1])])),
            hips: bone("pelvis"),
            hems: hems
                .map(|c| Hem {
                    offset: vec3(&c["offset"]),
                    tangent: vec3(&c["tangent"]),
                    width: c["width"].as_f64().unwrap_or(0.16) as f32,
                    length: c["length"].as_f64().unwrap_or(0.6) as f32,
                })
                .collect(),
        }
    }
}

fn shrunk(image: &Image, most: u32) -> Image {
    let step = image.width.max(image.height).div_ceil(most).max(1);
    if step == 1 {
        return image.clone();
    }
    let (width, height) = ((image.width / step).max(1), (image.height / step).max(1));
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let texels = (0..step * step)
                .map(|n| ((y * step + n / step) * image.width + x * step + n % step) as usize * 4);
            let sum = texels.fold([0u32; 4], |sum, at| {
                std::array::from_fn(|k| sum[k] + u32::from(image.rgba[at + k]))
            });
            rgba.extend(sum.map(|v| (v / (step * step)) as u8));
        }
    }
    Image {
        width,
        height,
        rgba,
    }
}

fn stamp(rgba: &mut [u8], size: u32, spot: Rect, image: &Image) {
    for y in 0..spot.h + 2 {
        for x in 0..spot.w + 2 {
            let from = (y.saturating_sub(1).min(spot.h - 1) * spot.w
                + x.saturating_sub(1).min(spot.w - 1)) as usize
                * 4;
            let to = ((spot.y + y - 1) * size + spot.x + x - 1) as usize * 4;
            rgba[to..to + 4].copy_from_slice(&image.rgba[from..from + 4]);
        }
    }
}

impl Sheet {
    fn pack(images: &[Option<Image>]) -> Result<Sheet, ModelError> {
        let blank = Rect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        };
        if images.iter().all(Option::is_none) {
            return Ok(Sheet {
                paint: None,
                spots: vec![None; images.len()],
                white: blank,
            });
        }
        for most in [1024, 512, 256] {
            let images: Vec<Option<Image>> = images
                .iter()
                .map(|i| i.as_ref().map(|i| shrunk(i, most)))
                .collect();
            let mut atlas = Atlas::new(SHEET, SHEET);
            let Some(white) = atlas.alloc(WHITE, WHITE) else {
                continue;
            };
            let spots: Vec<Option<Rect>> = images
                .iter()
                .map(|i| i.as_ref().and_then(|i| atlas.alloc(i.width, i.height)))
                .collect();
            if spots
                .iter()
                .zip(&images)
                .any(|(spot, image)| spot.is_none() && image.is_some())
            {
                continue;
            }
            let mut rgba = vec![0; (SHEET * SHEET * 4) as usize];
            stamp(
                &mut rgba,
                SHEET,
                white,
                &Image {
                    width: WHITE,
                    height: WHITE,
                    rgba: vec![255; (WHITE * WHITE * 4) as usize],
                },
            );
            for (spot, image) in spots
                .iter()
                .zip(&images)
                .filter_map(|(spot, image)| Some((spot.as_ref()?, image.as_ref()?)))
            {
                stamp(&mut rgba, SHEET, *spot, image);
            }
            let tall = spots
                .iter()
                .flatten()
                .chain([&white])
                .map(|r| r.y + r.h + 1)
                .max()
                .unwrap_or(1)
                .next_power_of_two()
                .min(SHEET);
            rgba.truncate((SHEET * tall * 4) as usize);
            return Ok(Sheet {
                paint: Some(Paint {
                    size: [SHEET, tall],
                    rgba,
                }),
                spots,
                white,
            });
        }
        Err(ModelError::Unsupported("textures larger than one sheet"))
    }

    fn uv(&self, image: Option<usize>, uv: [f32; 2]) -> [u16; 2] {
        let Some(paint) = &self.paint else {
            return [0; 2];
        };
        let (spot, uv) = match image.and_then(|i| self.spots.get(i).copied().flatten()) {
            Some(spot) => (spot, uv),
            None => (self.white, [0.5; 2]),
        };
        let place = |from: u32, len: u32, k: f32, size: u32| {
            ((from as f32 + len as f32 * k) / size as f32 * 65535.0).round() as u16
        };
        [
            place(spot.x, spot.w, uv[0], paint.size[0]),
            place(spot.y, spot.h, uv[1], paint.size[1]),
        ]
    }
}

fn surface(figure: &Figure, sheet: Sheet) -> Result<Surface, ModelError> {
    if figure.bones.len() > MAX_JOINTS {
        return Err(ModelError::Unsupported("more joints than one body holds"));
    }
    let indices = figure
        .indices
        .iter()
        .map(|&i| u16::try_from(i))
        .collect::<Result<Vec<u16>, _>>()
        .map_err(|_| ModelError::Unsupported("more than 65535 vertices"))?;
    let bytes = |v: [f32; 4]| v.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);
    let vertices = figure
        .corners
        .iter()
        .map(|c| {
            let [x, y, z] = c.normal.map(|v| (v.clamp(-1.0, 1.0) * 127.0).round() as i8);
            MeshVertex {
                position: c.position,
                normal: [x, y, z, 0],
                color: bytes(c.color),
                joints: c.bones.map(|b| b as u8),
                weights: bytes(c.weights),
                uv: sheet.uv(c.image, c.uv),
            }
        })
        .collect();
    Ok(Surface {
        vertices,
        indices,
        paint: sheet.paint,
    })
}

impl Cast {
    pub fn new(model: &Model) -> Result<Cast, ModelError> {
        let figure = model.figure()?;
        let surface = surface(&figure, Sheet::pack(&model.images)?)?;
        Ok(Cast {
            surface: Rc::new(surface),
            bones: figure.bones,
            sockets: Sockets::read(model),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(side: u32, tone: u8) -> Option<Image> {
        Some(Image {
            width: side,
            height: side,
            rgba: vec![tone; (side * side * 4) as usize],
        })
    }

    #[test]
    fn every_picture_and_plain_colors_share_one_sheet() {
        let sheet = Sheet::pack(&[
            picture(1024, 10),
            None,
            picture(1024, 20),
            picture(1500, 30),
        ])
        .unwrap();
        let paint = sheet.paint.as_ref().unwrap();
        let texel = |uv: [u16; 2]| {
            let [x, y] = [0, 1].map(|i| (f32::from(uv[i]) / 65535.0 * paint.size[i] as f32) as u32);
            paint.rgba[((y * paint.size[0] + x) * 4) as usize]
        };
        let seen = [Some(0), Some(1), Some(2), Some(3), None]
            .map(|image| texel(sheet.uv(image, [0.5; 2])));
        assert_eq!(seen, [10, 255, 20, 30, 255]);
    }
}
