use super::bindings::{self, Binding};
use std::cell::RefCell;
use std::collections::HashMap;
use ume_engine::chardef::{ImageData, Sprite};
use ume_model3d::{Facing, Raster};

const EDGE: usize = 448;
const FILL: f32 = 0.9;
const FEET: f32 = 0.97;

type Faces = HashMap<(String, bool), (u64, Option<Sprite>)>;

thread_local! {
    static FACES: RefCell<Faces> = RefCell::new(HashMap::new());
}

fn photograph(b: &mut Binding) -> Option<Sprite> {
    let edge = EDGE as f32;
    let idle = b.states.resolve_anim("idle")?;
    b.model.pose_binding(idle, 0, &mut b.posed);
    let mut camera = b.camera;
    camera.pixels_per_unit *= edge * FILL / b.height;
    b.model.project(
        &b.posed,
        &camera,
        Facing::Right,
        [edge / 2.0, edge * FEET],
        &mut b.triangles,
    );
    let mut raster = Raster::new(EDGE, EDGE, 2);
    let mut pixels = vec![0; EDGE * EDGE * 4];
    raster.draw(&b.triangles, &b.model.images);
    raster.resolve(&mut pixels);
    let image = ImageData::new(EDGE as u32, EDGE as u32, pixels);
    Some(Sprite {
        image: Some(image),
        width: edge,
        height: edge,
        axis_x: edge / 2.0,
        axis_y: edge * FEET,
        scale: 1.0,
    })
}

pub(super) fn of_form(character: &str, awakened: bool) -> Option<Sprite> {
    let revision = super::specs::revision(character);
    let key = (character.to_string(), awakened);
    if let Some(found) = FACES.with(|faces| {
        faces
            .borrow()
            .get(&key)
            .filter(|(seen, _)| *seen == revision)
            .map(|(_, face)| face.clone())
    }) {
        return found;
    }
    let face = bindings::with(character, awakened, photograph).flatten();
    FACES.with(|faces| faces.borrow_mut().insert(key, (revision, face.clone())));
    face
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_transformed_model_is_photographed_as_itself() {
        for (id, _) in ume_content::MODELS {
            let [plain, awakened] = [false, true].map(|form| {
                super::of_form(id, form)
                    .and_then(|face| face.image)
                    .expect("face")
            });
            assert!(
                plain.rgba().chunks(4).filter(|px| px[3] > 0).count() > 5000,
                "{id} is out of the picture"
            );
            let has_two_models = crate::model3d::specs::has_awakened_model(id);
            assert_eq!(plain.rgba() != awakened.rgba(), has_two_models, "{id}");
        }
    }
}
