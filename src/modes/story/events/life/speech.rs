use ume_engine::matchs::Match;

const TALK_TICKS: i32 = 170;
const SHOUT_TICKS: i32 = 58;
const MOST: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Say {
    pub text: &'static str,
    pub loud: bool,
    pub x: f32,
    pub lane: f32,
    pub tall: f32,
    pub age: i32,
    pub who: Option<u16>,
}

impl Say {
    fn over(&self) -> bool {
        self.age > if self.loud { SHOUT_TICKS } else { TALK_TICKS }
    }

    pub fn fade(&self) -> f32 {
        let left = if self.loud { SHOUT_TICKS } else { TALK_TICKS } - self.age;
        (left as f32 / 14.0).clamp(0.0, 1.0)
    }
}

#[derive(Default)]
pub struct Speech {
    pub lines: Vec<Say>,
}

impl Speech {
    pub fn add(&mut self, say: Say) {
        self.lines
            .retain(|line| line.who.is_none() || line.who != say.who || line.loud != say.loud);
        if self.lines.len() >= MOST {
            self.lines.remove(0);
        }
        self.lines.push(say);
    }

    pub fn step(&mut self, m: &Match) {
        for line in &mut self.lines {
            line.age += 1;
            let speaker = line.who.filter(|_| !line.loud).and_then(|who| {
                m.objects
                    .dangers
                    .iter()
                    .find(|d| d.kind == who && d.is_standing())
            });
            if let Some(speaker) = speaker {
                (line.x, line.lane) = (speaker.x, speaker.lane);
            }
        }
        self.lines.retain(|line| !line.over());
    }
}
