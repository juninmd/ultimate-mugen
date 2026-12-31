use super::*;
use crate::chardef::Source;
use std::borrow::Cow;

impl Fighter {
    pub fn sprite_def(&self) -> &Arc<CharDef> {
        &self.def
    }

    pub fn sprite_frame(&self) -> Option<Cow<'_, AnimFrame>> {
        let fr = self.frame()?;
        let own = self.own_sprite(fr);
        if self.elem > 0 && own.interp.is_some() {
            if let Some(prev) = self.anim().and_then(|anim| anim.frames.get(self.elem - 1)) {
                if let Some(blended) =
                    super::interpolate::frame(prev, &own, self.elem_time, fr.time)
                {
                    return Some(Cow::Owned(blended));
                }
            }
        }
        Some(own)
    }

    pub fn own_sprite<'a>(&self, fr: &'a AnimFrame) -> Cow<'a, AnimFrame> {
        let key = (fr.group, fr.index);
        if Arc::ptr_eq(&self.anim_def, &self.def)
            || self.def.source == Source::Mugen
            || self.def.sprites.contains_key(&key)
        {
            return Cow::Borrowed(fr);
        }
        let pose = std::iter::once(fr.group)
            .chain(anim_fallback(fr.group).iter().copied())
            .find_map(|no| self.def.anims.get(&no)?.frames.first())
            .map(|own| (own.group, own.index));
        match pose {
            Some((group, index)) => Cow::Owned(AnimFrame {
                group,
                index,
                ..fr.clone()
            }),
            None => Cow::Borrowed(fr),
        }
    }
}
