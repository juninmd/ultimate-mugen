use super::{App, Mode, Screen};
use crate::i18n::tr3;
use crate::keybinds::label;
use crate::ring3d::Load;
use crate::session::Session;

pub(crate) const SLOT: usize = 16;
pub(crate) const RING_NAME: &str = "Olho da Maré";
const OPENING_PAIR: [&str; 2] = ["umf:alvor", "umf:vespera"];

impl App {
    pub(crate) fn open_arena3d(&mut self) {
        self.set_mode(Mode::Arena3d);
        let _ = crate::ring3d::load();
        let seat = |id: &str| {
            self.reg
                .chars
                .iter()
                .position(|c| c.id == id && !c.broken.get())
        };
        if !crate::model3d::is_3d(&self.reg.chars[self.sel.0].id) {
            let [hero, rival] = OPENING_PAIR.map(seat);
            self.sel.0 = hero.unwrap_or(self.sel.0);
            self.sel.1 = rival.unwrap_or(self.sel.1);
        }
        self.go(Screen::Select {
            cur: [self.sel.0, self.sel.1],
            picking: 0,
            picked: [None, None],
        });
    }

    pub(crate) fn arena3d_ready(&self) -> Result<bool, String> {
        if self.mode != Mode::Arena3d {
            return Ok(true);
        }
        match crate::ring3d::load() {
            Load::Ready(_) => Ok(true),
            #[cfg(feature = "model3d")]
            Load::Waiting => Ok(false),
            Load::Failed => Err(tr3(
                "Não deu para carregar a arena 3D. Tente de novo.",
                "The 3D arena could not be loaded. Try again.",
                "No se pudo cargar la arena 3D. Inténtalo otra vez.",
            )
            .into()),
        }
    }

    pub(super) fn arena3d_session(&self, sess: &mut Session) {
        sess.m.enable_ring3d();
        crate::boss_arena::dress(sess, RING_NAME, crate::stages::StageKind::Spirit);
        crate::model3d::warm(&sess.m);
        sess.r.ring.aim_side_view(self.ring_side_view);
    }

    pub(super) fn arena3d_hint(&self) -> String {
        if self.c.touch.enabled {
            return tr3(
                "Direcional: chegar perto e rodear  ·  CÂM. troca a câmera",
                "Stick: close in and circle  ·  CAM. switches the camera",
                "Palanca: acércate y rodea  ·  CÁM. cambia la cámara",
            )
            .into();
        }
        if self.c.pad_info.first().is_some_and(|pad| pad.connected) {
            return tr3(
                "Direcional: chegar perto e rodear  ·  R2 pula  ·  R1 esquiva  ·  L1 defende  ·  L2 troca a câmera",
                "Stick: close in and circle  ·  R2 jump  ·  R1 dodge  ·  L1 guard  ·  L2 switch camera",
                "Palanca: acércate y rodea  ·  R2 salta  ·  R1 esquiva  ·  L1 defiende  ·  L2 cambia la cámara",
            )
            .into();
        }
        let k = &self.c.keys.slots[0];
        let [camera, jump, dodge, guard] = [14, 16, 17, 18].map(|i| label(k[i]));
        tr3(
            &format!("Setas: chegar perto e rodear  ·  {jump} pula  ·  {dodge} esquiva  ·  {guard} defende  ·  {camera} troca a câmera"),
            &format!("Arrows: close in and circle  ·  {jump} jump  ·  {dodge} dodge  ·  {guard} guard  ·  {camera} switch camera"),
            &format!("Flechas: acércate y rodea  ·  {jump} salta  ·  {dodge} esquiva  ·  {guard} defiende  ·  {camera} cambia la cámara"),
        )
        .into()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn arena3d_report(&self) -> String {
        let Some((s, ring)) = self
            .session
            .as_ref()
            .and_then(|s| Some((s, s.m.ring3d.as_ref()?)))
        else {
            return "null".into();
        };
        let spots: Vec<String> =
            s.m.roots()
                .map(|f| ring.point(f.pos.x, 0.0))
                .map(|[x, z]| format!("[{x:.1},{z:.1}]"))
                .collect();
        format!(
            "{{\"side_view\":{},\"spots\":[{}]}}",
            s.r.ring.side_view(),
            spots.join(",")
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn pad_kind(&self) -> i32 {
        let paused = if self.session.as_ref().is_some_and(|s| s.paused) {
            2
        } else {
            0
        };
        match (&self.screen, &self.session) {
            (Screen::Fight, Some(s)) if s.m.ring3d.is_some() => 2 + paused,
            (Screen::Fight, Some(s)) if s.m.lanes.active => 5 + paused,
            (Screen::Fight, _) => 1 + paused,
            _ => 0,
        }
    }
}
