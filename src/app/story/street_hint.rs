use crate::app::App;
use crate::i18n::tr3;
use crate::keybinds::label;

impl App {
    pub(crate) fn street_hint(&self) -> String {
        if self.c.touch.enabled {
            return tr3(
                "Direcional pra cima e pra baixo: andar na rua  ·  PULO pula  ·  ESQ. esquiva",
                "Stick up and down: walk the street  ·  JUMP jumps  ·  DODGE dodges",
                "Palanca arriba y abajo: caminar por la calle  ·  SALTO salta  ·  ESQ. esquiva",
            )
            .into();
        }
        if self.c.pad_info.first().is_some_and(|pad| pad.connected) {
            return tr3(
                "Direcional pra cima e pra baixo: andar na rua  ·  R2 pula  ·  R1 esquiva  ·  L1 defende",
                "Stick up and down: walk the street  ·  R2 jump  ·  R1 dodge  ·  L1 guard",
                "Palanca arriba y abajo: caminar por la calle  ·  R2 salta  ·  R1 esquiva  ·  L1 defiende",
            )
            .into();
        }
        let k = &self.c.keys.slots[0];
        let [up, down, jump, dodge, guard] = [0, 1, 16, 17, 18].map(|i| label(k[i]));
        tr3(
            &format!("{up} / {down}: andar na rua  ·  {jump} pula  ·  {dodge} esquiva  ·  {guard} defende"),
            &format!("{up} / {down}: walk the street  ·  {jump} jump  ·  {dodge} dodge  ·  {guard} guard"),
            &format!("{up} / {down}: caminar por la calle  ·  {jump} salta  ·  {dodge} esquiva  ·  {guard} defiende"),
        )
        .into()
    }
}
