use std::rc::Rc;
use ume_arena3d_view::Cast;
use ume_model3d::Model;

pub enum Load {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Waiting,
    Ready(Rc<Cast>),
    Failed,
}

fn build(arena: &[u8]) -> Load {
    match Model::from_glb(arena).and_then(|model| Cast::new(&model)) {
        Ok(cast) => Load::Ready(Rc::new(cast)),
        Err(error) => {
            eprintln!("arena 3d: {error}");
            Load::Failed
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> Load {
    thread_local! {
        static ARENA: Load = build(ume_content::arena3d::ARENA);
    }
    ARENA.with(Load::again)
}

#[cfg(target_arch = "wasm32")]
pub use web::load;

impl Load {
    fn again(&self) -> Load {
        match self {
            Load::Waiting => Load::Waiting,
            Load::Ready(cast) => Load::Ready(cast.clone()),
            Load::Failed => Load::Failed,
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{build, Load};
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        fn ume_fetch_asset(path: &str) -> js_sys::Promise;
    }

    thread_local! {
        static ARENA: RefCell<Option<Load>> = const { RefCell::new(None) };
    }

    pub fn load() -> Load {
        ARENA.with(|arena| {
            let mut arena = arena.borrow_mut();
            let now = arena.as_ref().map(Load::again);
            match now {
                Some(Load::Failed) => {
                    *arena = None;
                    Load::Failed
                }
                Some(known) => known,
                None => {
                    *arena = Some(Load::Waiting);
                    wasm_bindgen_futures::spawn_local(async {
                        let file = wasm_bindgen_futures::JsFuture::from(ume_fetch_asset(
                            "assets/arena3d/arena.glb",
                        ))
                        .await;
                        let loaded = file.map_or(Load::Failed, |bytes| {
                            build(&js_sys::Uint8Array::new(&bytes).to_vec())
                        });
                        ARENA.with(|arena| *arena.borrow_mut() = Some(loaded));
                    });
                    Load::Waiting
                }
            }
        })
    }
}
