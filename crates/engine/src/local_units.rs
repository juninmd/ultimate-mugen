const STEPS: f64 = 100.0;
const DRIFT: f64 = 2e-3;

pub(crate) fn to_local(world: f32, scale: f32) -> f64 {
    let local = world as f64 / scale as f64;
    if is_power_of_two(scale) {
        return local;
    }
    let step = (local * STEPS).round() / STEPS;
    if (local - step).abs() < DRIFT {
        step
    } else {
        local
    }
}

fn is_power_of_two(scale: f32) -> bool {
    scale.to_bits() & 0x007f_ffff == 0
}

#[cfg(test)]
mod tests {
    use super::{to_local, STEPS};

    #[test]
    fn a_resized_fighter_reads_back_the_number_its_script_wrote() {
        for scale in [0.836_f32, 0.952, 1.05, 1.241, 1.65, 1.85] {
            for script in [-200.0_f32, -80.0, -4.7, 0.25, 2.5, 300.0] {
                assert_eq!(
                    to_local(script * scale, scale),
                    (script as f64 * STEPS).round() / STEPS
                );
            }
        }
    }

    #[test]
    fn a_fighter_at_an_exact_scale_reads_its_own_bits() {
        for scale in [0.25_f32, 0.5, 1.0, 2.0] {
            assert_eq!(
                to_local(0.300_000_04, scale),
                0.300_000_04_f32 as f64 / scale as f64
            );
        }
    }

    #[test]
    fn a_value_between_two_steps_is_kept() {
        let world = 1.234_5_f32 * 1.05;
        assert_eq!(to_local(world, 1.05), world as f64 / 1.05_f32 as f64);
    }
}
