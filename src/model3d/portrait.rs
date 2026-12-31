use std::cell::RefCell;
use std::collections::HashMap;
use ume_engine::chardef::{ImageData, Sprite};

thread_local! {
    static PORTRAITS: RefCell<HashMap<String, (u64, Option<Sprite>)>> = RefCell::new(HashMap::new());
}

fn decode(bytes: &[u8]) -> Option<Sprite> {
    let png = ume_formats::png::decode_png(bytes).ok()?;
    let rgba = png.rgba?;
    Some(Sprite {
        image: Some(ImageData::new(png.width, png.height, rgba)),
        width: png.width as f32,
        height: png.height as f32,
        axis_x: 0.0,
        axis_y: 0.0,
        scale: 1.0,
    })
}

pub(super) fn portrait(character: &str) -> Option<Sprite> {
    let revision = super::specs::revision(character);
    PORTRAITS.with(|cache| {
        if let Some((_, found)) = cache
            .borrow()
            .get(character)
            .filter(|(seen, _)| *seen == revision)
        {
            return found.clone();
        }
        let found = super::specs::portrait(character).and_then(|png| decode(&png));
        cache
            .borrow_mut()
            .insert(character.to_string(), (revision, found.clone()));
        found
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_built_in_model_loads_with_its_portrait() {
        for (id, _) in ume_content::MODELS {
            let portrait = super::portrait(id).expect("portrait");
            assert!(portrait.width > 100.0, "{id}");
            for awakened in [false, true] {
                let spec = crate::model3d::specs::spec(id, awakened).expect("spec");
                ume_model3d::Model::from_glb(&spec.glb).expect("model");
                let states = std::str::from_utf8(&spec.states).expect("utf-8");
                ume_model3d::StateMap::from_json(states).expect("states");
            }
        }
    }

    #[test]
    fn a_fighter_without_a_model_has_no_portrait() {
        assert!(super::portrait("no_such_fighter").is_none());
    }
}
