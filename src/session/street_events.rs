use super::Session;
use crate::story::events::StreetEvents;

impl Session {
    pub(super) fn step_street_events(&mut self) {
        let Some(events) = self.events.as_mut() else {
            return;
        };
        for event in &self.m.objects.events {
            events.saw(event);
        }
        events.step(&mut self.m, &mut self.pilots, &mut self.vfx.sfx);
        self.vfx.street_sky(&self.m, &events.life.sky);
    }

    pub(crate) fn set_street_events(&mut self, events: Option<StreetEvents>) {
        if let Some(mut old) = self.events.take() {
            old.dismiss(&mut self.m, &mut self.pilots);
        }
        self.events = events.map(Box::new);
    }
}
