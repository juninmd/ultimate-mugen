use ume_native::MenuStats;

type Curve = &'static [(f32, f32)];

const FORCE: Curve = &[
    (60.0, 45.0),
    (80.0, 58.0),
    (90.0, 66.0),
    (100.0, 72.0),
    (110.0, 77.0),
    (125.0, 83.0),
    (140.0, 88.0),
    (160.0, 93.0),
    (182.0, 98.0),
    (200.0, 99.0),
];
const LIFE: Curve = &[
    (500.0, 45.0),
    (800.0, 60.0),
    (950.0, 70.0),
    (1000.0, 75.0),
    (1120.0, 83.0),
    (1300.0, 90.0),
    (1550.0, 96.0),
    (2000.0, 99.0),
];
const SPEED: Curve = &[
    (1.0, 45.0),
    (2.1, 62.0),
    (2.7, 70.0),
    (3.5, 78.0),
    (4.2, 84.0),
    (5.2, 92.0),
    (7.5, 99.0),
];
const POWER: Curve = &[
    (300.0, 50.0),
    (600.0, 66.0),
    (760.0, 75.0),
    (870.0, 81.0),
    (970.0, 87.0),
    (1060.0, 93.0),
    (1180.0, 98.0),
    (1500.0, 99.0),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Rating {
    pub force: f32,
    pub life: f32,
    pub speed: f32,
    pub power: f32,
}

fn grade(curve: Curve, value: f64) -> f32 {
    let value = if value.is_finite() { value as f32 } else { 0.0 };
    let end = curve
        .iter()
        .position(|&(at, _)| at >= value)
        .unwrap_or(curve.len());
    if end == 0 {
        return curve[0].1;
    }
    let Some(&(right, high)) = curve.get(end) else {
        return curve[curve.len() - 1].1;
    };
    let (left, low) = curve[end - 1];
    low + (high - low) * (value - left) / (right - left)
}

impl Rating {
    pub(crate) fn of(stats: MenuStats) -> Self {
        Rating {
            force: grade(FORCE, stats.attack),
            life: grade(LIFE, stats.life),
            speed: grade(SPEED, stats.walk),
            power: grade(POWER, stats.power),
        }
    }

    pub(crate) fn team(members: impl IntoIterator<Item = Rating>) -> Option<Rating> {
        let (sum, count) =
            members
                .into_iter()
                .fold((Rating::default(), 0.0), |(sum, count), one| {
                    (
                        Rating {
                            force: sum.force + one.force,
                            life: sum.life + one.life,
                            speed: sum.speed + one.speed,
                            power: sum.power + one.power,
                        },
                        count + 1.0,
                    )
                });
        (count > 0.0).then(|| Rating {
            force: sum.force / count,
            life: sum.life / count,
            speed: sum.speed / count,
            power: sum.power / count,
        })
    }

    pub(crate) fn overall(self) -> f32 {
        0.35 * self.force + 0.35 * self.power + 0.2 * self.life + 0.1 * self.speed
    }

    pub(crate) fn rows(self) -> [f32; 4] {
        [self.force, self.life, self.speed, self.power]
    }
}

pub(crate) fn lead(left: f32, right: f32) -> i32 {
    left.round() as i32 - right.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter(attack: f64, life: f64, walk: f64, power: f64) -> Rating {
        Rating::of(MenuStats {
            attack,
            life,
            walk,
            power,
        })
    }

    #[test]
    fn a_stronger_level_never_gets_a_lower_grade() {
        for curve in [FORCE, LIFE, SPEED, POWER] {
            let top = curve[curve.len() - 1].0 * 1.5;
            let grades: Vec<f32> = (0..=400)
                .map(|i| grade(curve, f64::from(top * i as f32 / 400.0)))
                .collect();
            assert!(
                grades.windows(2).all(|pair| pair[0] <= pair[1]),
                "{grades:?}"
            );
            assert!(grades.iter().all(|grade| (45.0..=99.0).contains(grade)));
        }
        assert_eq!(grade(FORCE, f64::NAN), 45.0);
    }

    #[test]
    fn a_huge_life_does_not_outrank_a_stronger_fighter() {
        let cosmic = fighter(170.0, 1150.0, 3.0, 1060.0);
        let tank = fighter(122.0, 1400.0, 2.4, 870.0);
        assert!(lead(cosmic.overall(), tank.overall()) >= 5);
    }

    #[test]
    fn a_team_is_worth_the_average_of_its_fighters() {
        let (weak, strong) = (
            fighter(80.0, 800.0, 2.0, 600.0),
            fighter(182.0, 1300.0, 4.0, 1180.0),
        );
        let team = Rating::team([weak, strong]).unwrap();
        assert!((team.overall() - (weak.overall() + strong.overall()) / 2.0).abs() < 0.01);
        assert_eq!(Rating::team([]), None);
    }
}
