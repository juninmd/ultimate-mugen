use super::Fighter;
use std::sync::Arc;

impl Fighter {
    pub fn script_unit(&self) -> f32 {
        if Arc::ptr_eq(&self.st_def, &self.def) {
            self.lscl
        } else {
            self.st_def.units()
        }
    }
}
