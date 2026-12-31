use super::{Category, Diagnostics};
use std::collections::BTreeSet;

impl Diagnostics {
    pub fn affected_states(&self) -> usize {
        self.findings
            .iter()
            .map(|f| f.state)
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub fn clean_share(&self, total_states: usize) -> f32 {
        if total_states == 0 {
            return 1.0;
        }
        total_states.saturating_sub(self.affected_states()) as f32 / total_states as f32
    }

    pub fn ranked(&self) -> Vec<(Category, &str, usize)> {
        let mut out: Vec<(Category, &str, usize)> = Vec::new();
        for category in [
            Category::Controller,
            Category::Trigger,
            Category::Redirection,
            Category::StringTrigger,
            Category::AssertFlag,
            Category::Parameter,
        ] {
            for (name, hits) in self.distinct(category) {
                let states: BTreeSet<i32> = hits.iter().map(|h| h.state).collect();
                out.push((category, name, states.len()));
            }
        }
        out.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)).then(a.1.cmp(b.1)));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Category, Diagnostics, Finding};

    fn finding(category: Category, name: &str, state: i32) -> Finding {
        Finding {
            category,
            name: name.into(),
            file: "c.cns".into(),
            state,
        }
    }

    #[test]
    fn clean_share_counts_states_without_any_finding() {
        let d = Diagnostics {
            findings: vec![
                finding(Category::Controller, "zap", 200),
                finding(Category::Trigger, "zork", 200),
                finding(Category::Parameter, "hitdef.foo", 300),
            ],
        };
        assert_eq!(d.affected_states(), 2);
        assert!((d.clean_share(10) - 0.8).abs() < 1e-6);
        assert_eq!(Diagnostics::default().clean_share(0), 1.0);
        assert_eq!(d.clean_share(1), 0.0);
    }

    #[test]
    fn ranked_puts_the_most_widespread_problem_first() {
        let d = Diagnostics {
            findings: vec![
                finding(Category::Parameter, "hitdef.foo", 1),
                finding(Category::Controller, "zap", 2),
                finding(Category::Controller, "zap", 3),
            ],
        };
        let ranked = d.ranked();
        assert_eq!(ranked[0], (Category::Controller, "zap", 2));
        assert_eq!(ranked[1], (Category::Parameter, "hitdef.foo", 1));
    }
}
