use super::lookup::find_native;
use super::types::NativeChar;
use std::borrow::Cow;
use std::sync::{Arc, Mutex, Weak};
use ume_engine::chardef::CharDef;

struct Body {
    fighter: Weak<NativeChar>,
    art: u64,
    pal_no: i32,
    with_images: bool,
    def: Weak<CharDef>,
}

static BODIES: Mutex<Vec<Body>> = Mutex::new(Vec::new());

fn links(nc: &NativeChar) -> impl Iterator<Item = &str> {
    nc.abilities
        .iter()
        .flat_map(|abilities| &abilities.forms)
        .filter_map(|form| form.character.as_deref())
}

pub fn has_links(nc: &NativeChar) -> bool {
    links(nc).next().is_some()
}

pub fn links_revision(nc: &NativeChar) -> u64 {
    links(nc).enumerate().fold(0, |revision, (n, id)| {
        let found = find_native(id).map_or(0, |fighter| {
            Arc::as_ptr(&fighter) as u64 ^ super::pack::revision(fighter.sprite_dir())
        });
        revision.rotate_left(7) ^ found.wrapping_mul(2 * n as u64 + 1)
    })
}

pub(super) fn installed(nc: &NativeChar) -> Cow<'_, NativeChar> {
    if links(nc).all(|id| find_native(id).is_some()) {
        return Cow::Borrowed(nc);
    }
    let mut nc = nc.clone();
    let Some(abilities) = &mut nc.abilities else {
        return Cow::Owned(nc);
    };
    let kept: Vec<bool> = abilities
        .forms
        .iter()
        .map(|form| {
            form.character
                .as_deref()
                .is_none_or(|id| find_native(id).is_some())
        })
        .collect();
    let keep = |index: usize| kept.get(index).copied().unwrap_or(true);
    let mut at = 0..;
    abilities.forms.retain(|_| at.next().is_some_and(keep));
    if nc.speech.transform.len() == kept.len() {
        let mut at = 0..;
        nc.speech.transform.retain(|_| at.next().is_some_and(keep));
    }
    Cow::Owned(nc)
}

fn without_links(nc: &NativeChar) -> NativeChar {
    let mut nc = nc.clone();
    if let Some(abilities) = &mut nc.abilities {
        abilities.forms.retain(|form| form.character.is_none());
    }
    nc
}

pub(super) fn body(id: &str, pal_no: i32, with_images: bool) -> Option<Arc<CharDef>> {
    let fighter = find_native(id)?;
    let art = super::pack::revision(fighter.sprite_dir());
    let mut bodies = BODIES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    bodies.retain(|body| body.def.strong_count() > 0);
    let same = |body: &&Body| {
        std::ptr::eq(body.fighter.as_ptr(), Arc::as_ptr(&fighter))
            && (body.art, body.pal_no, body.with_images) == (art, pal_no, with_images)
    };
    if let Some(def) = bodies.iter().find(same).and_then(|body| body.def.upgrade()) {
        return Some(def);
    }
    let def = Arc::new(super::compile::compile_native_with(
        &without_links(&fighter),
        pal_no,
        with_images,
        None,
    ));
    bodies.push(Body {
        fighter: Arc::downgrade(&fighter),
        art,
        pal_no,
        with_images,
        def: Arc::downgrade(&def),
    });
    Some(def)
}
