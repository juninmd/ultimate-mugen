use super::with;
use ume_render::Card;

pub fn set_card(card: Option<Card>) {
    with(|f| f.canvas.batch.card = card);
}
