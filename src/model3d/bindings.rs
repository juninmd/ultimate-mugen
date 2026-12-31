use std::cell::RefCell;
use std::collections::HashMap;
use ume_arena3d_view::Cast;
use ume_model3d::model::Posed;
use ume_model3d::{Blade, Camera, Model, Springs, StateMap, Triangle};

pub(super) struct Binding {
    pub model: Model,
    pub states: StateMap,
    pub springs: Option<Springs>,
    pub blade: Option<(Blade, crate::gfx::Color)>,
    pub camera: Camera,
    pub posed: Posed,
    pub triangles: Vec<Triangle>,
    pub anim_names: HashMap<i32, String>,
    pub height: f32,
    pub cast: Option<Cast>,
    pub look: serde_json::Value,
}

fn anim_names(character: &str) -> HashMap<i32, String> {
    let Some(native) = ume_native::find_native(character) else {
        return HashMap::new();
    };
    ume_native::anim_numbers(&native)
        .into_iter()
        .map(|(name, number)| (number, name))
        .collect()
}

fn load(character: &str, awakened: bool) -> Option<Binding> {
    let spec = super::specs::spec(character, awakened)?;
    let model = Model::from_glb(&spec.glb).ok()?;
    let states = StateMap::from_json(std::str::from_utf8(&spec.states).ok()?).ok()?;
    let mut camera = Camera::fit_height(&model, spec.height);
    if let Some(idle) = states.resolve_anim("idle") {
        camera = camera.stand_on(&model, idle);
    }
    let description: serde_json::Value = serde_json::from_slice(&spec.states).ok()?;
    let springs = Springs::from_json(&model, &description["springs"]);
    let edge = &description["blade"];
    let blade = Blade::from_json(&model, edge).map(|blade| {
        (
            blade,
            crate::ui::hex(edge["color"].as_str().unwrap_or("ffffff")),
        )
    });
    Some(Binding {
        cast: Cast::new(&model)
            .map_err(|e| eprintln!("{character}: {e}"))
            .ok(),
        look: description["look"].clone(),
        springs,
        blade,
        model,
        states,
        camera,
        posed: Posed::default(),
        triangles: Vec::new(),
        anim_names: anim_names(character),
        height: spec.height,
    })
}

thread_local! {
    static CACHE: RefCell<HashMap<(String, bool), (u64, Option<Binding>)>> = RefCell::new(HashMap::new());
}

pub(super) fn with<R>(
    character: &str,
    awakened: bool,
    run: impl FnOnce(&mut Binding) -> R,
) -> Option<R> {
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let revision = super::specs::revision(character);
        let (seen, binding) = cache
            .entry((character.to_string(), awakened))
            .or_insert_with(|| (revision, load(character, awakened)));
        if *seen != revision && revision != 0 {
            (*seen, *binding) = (revision, load(character, awakened));
        }
        binding.as_mut().map(run)
    })
}
