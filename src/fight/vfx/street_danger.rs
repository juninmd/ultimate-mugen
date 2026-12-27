use super::Vfx;
use ume_engine::stage_objects::ObjectEvent;

const SAFE: [f32; 3] = [0.55, 0.95, 1.0];
const IMPACT: [f32; 3] = [1.0, 0.74, 0.3];
const RUBBLE: [f32; 3] = [0.62, 0.52, 0.46];

impl Vfx {
    pub(super) fn street_danger(&mut self, event: ObjectEvent) {
        match event {
            ObjectEvent::Defused { x, lane } => {
                self.ring(x, lane - 24.0, 90.0, 0.5, 2.2, SAFE);
                self.spark_burst(x, lane - 24.0, 1.0, 18, 2.8, SAFE, 3.1);
                self.sfx.push("perfect");
            }
            ObjectEvent::DangerArrived { x, lane, falls, .. } => {
                if falls {
                    self.dust(x, lane, 12, 2.2, 0.6, RUBBLE);
                    self.debris(x, lane - 12.0, 5, RUBBLE);
                    self.ring(x, lane - 4.0, 46.0, 0.3, 1.8, IMPACT);
                    self.trauma = (self.trauma + 0.28).min(1.0);
                }
                self.sfx.push(if falls { "hitheavy" } else { "swingh" });
            }
            ObjectEvent::DangerHit { x, lane, .. } => {
                self.spark_burst(x, lane - 34.0, 1.0, 16, 4.0, IMPACT, 3.1);
                self.ring(x, lane - 34.0, 70.0, 0.35, 2.0, IMPACT);
                self.trauma = (self.trauma + 0.4).min(1.0);
                self.sfx.push("hitheavy");
            }
            _ => {}
        }
    }
}
