use crate::gfx::Texture2D;
use std::rc::Rc;
use ume_arena3d_view::Kit;

pub struct Assets {
    pub kit: Kit,
    pub faces: [Option<Texture2D>; 2],
}

pub enum Load {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Waiting,
    Ready(Rc<Assets>),
    Failed,
}

fn build([arena, alvor, vespera, face_a, face_b]: [&[u8]; 5]) -> Option<Assets> {
    let kit = Kit::read(arena, alvor, vespera).map_err(|e| eprintln!("arena 3d: {e}")).ok()?;
    Some(Assets { kit, faces: [crate::screen_art::decode(face_a), crate::screen_art::decode(face_b)] })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Load {
    use ume_content::arena3d::*;
    match build([ARENA, ALVOR, VESPERA, ALVOR_FACE, VESPERA_FACE]) {
        Some(assets) => Load::Ready(Rc::new(assets)),
        None => Load::Failed,
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::load;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{build, Load};
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        fn ume_fetch_asset(path: &str) -> js_sys::Promise;
    }

    const FILES: [&str; 5] = ["arena.glb", "alvor.glb", "vespera.glb", "alvor.png", "vespera.png"];

    thread_local! {
        static STATE: RefCell<Option<Load>> = const { RefCell::new(None) };
    }

    async fn fetch() -> Option<super::Assets> {
        let requests = FILES.map(|file| ume_fetch_asset(&format!("assets/arena3d/{file}")));
        let mut files = Vec::with_capacity(FILES.len());
        for request in requests {
            files.push(js_sys::Uint8Array::new(&js_sys::futures::JsFuture::from(request).await.ok()?).to_vec());
        }
        build(std::array::from_fn(|i| files[i].as_slice()))
    }

    pub fn load() -> Load {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            match &*state {
                Some(Load::Ready(assets)) => Load::Ready(assets.clone()),
                Some(Load::Waiting) => Load::Waiting,
                Some(Load::Failed) => {
                    *state = None;
                    Load::Failed
                }
                None => {
                    *state = Some(Load::Waiting);
                    wasm_bindgen_futures::spawn_local(async {
                        let loaded = fetch().await.map_or(Load::Failed, |assets| Load::Ready(Rc::new(assets)));
                        STATE.with(|state| *state.borrow_mut() = Some(loaded));
                    });
                    Load::Waiting
                }
            }
        })
    }
}
