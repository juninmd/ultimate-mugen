use super::{KeyMap, N, TAG, TAUNT};
use crate::gfx::KeyCode;

pub(super) fn make_room(keys: &mut [KeyCode; N]) {
    let [wanted, new_tag] = [TAUNT, TAG].map(|action| KeyMap::default().slots[0][action]);
    if keys[TAG] == wanted && !keys[..TAUNT].contains(&new_tag) {
        keys[TAG] = new_tag;
    }
}
