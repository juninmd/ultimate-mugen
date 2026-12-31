use crate::checksum::checksum;
use ggrs::{
    Config, GgrsError, GgrsRequest, Message, NonBlockingSocket, PredictRepeatLast, SessionBuilder,
};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use std::rc::Rc;
use ume_engine::matchs::{Event, Match};

pub struct Netplay<A>(PhantomData<A>);

impl<A: Clone + PartialEq + Eq + Hash + Debug + 'static> Config for Netplay<A> {
    type Input = u32;
    type InputPredictor = PredictRepeatLast;
    type State = Match;
    type Address = A;
}

pub struct Rollback {
    pub game: Match,
    pub rollbacks: u64,
    pub resimulated: u64,
    pub max_rollback_depth: u64,
    pub saves: VecDeque<(i32, u128)>,
}

const SAVE_HISTORY: usize = 256;
const STACK_INPUT_CAP: usize = 8;

impl Rollback {
    pub fn new(game: Match) -> Self {
        Rollback {
            game,
            rollbacks: 0,
            resimulated: 0,
            max_rollback_depth: 0,
            saves: VecDeque::new(),
        }
    }

    pub fn checksum_at(&self, frame: i32) -> Option<u128> {
        self.saves
            .iter()
            .find(|(f, _)| *f == frame)
            .map(|(_, c)| *c)
    }

    pub fn handle<A: Clone + PartialEq + Eq + Hash + Debug + 'static>(
        &mut self,
        requests: Vec<GgrsRequest<Netplay<A>>>,
    ) -> Vec<Event> {
        let mut saves = std::mem::take(&mut self.saves);
        for r in &requests {
            if let GgrsRequest::LoadGameState { frame, .. } = r {
                saves.retain(|(f, _)| *f <= *frame);
            }
        }
        let stats = drive(
            &mut self.game,
            requests,
            |m, inputs, _| m.tick(inputs),
            |frame, sum| {
                saves.retain(|(f, _)| *f < frame);
                saves.push_back((frame, sum));
                if saves.len() > SAVE_HISTORY {
                    saves.pop_front();
                }
            },
        );
        self.saves = saves;
        self.rollbacks += stats.rollbacks;
        self.resimulated += stats.resimulated;
        self.max_rollback_depth = self.max_rollback_depth.max(stats.max_depth);
        std::mem::take(&mut self.game.events)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriveStats {
    pub rollbacks: u64,
    pub resimulated: u64,
    pub advanced: u64,
    pub max_depth: u64,
}

pub fn drive<A, T, S>(
    game: &mut Match,
    requests: Vec<GgrsRequest<Netplay<A>>>,
    mut tick: T,
    mut saved: S,
) -> DriveStats
where
    A: Clone + PartialEq + Eq + Hash + Debug + 'static,
    T: FnMut(&mut Match, &[u32], bool),
    S: FnMut(i32, u128),
{
    let advances = requests
        .iter()
        .filter(|r| matches!(r, GgrsRequest::AdvanceFrame { .. }))
        .count();
    let mut stats = DriveStats::default();
    let mut current_depth = 0u64;
    let mut stack_keys = [0u32; STACK_INPUT_CAP];
    let mut overflow_keys = Vec::new();
    for r in requests {
        match r {
            GgrsRequest::SaveGameState { cell, frame } => {
                let sum = checksum(game);
                cell.save(frame, Some(game.clone()), Some(sum));
                saved(frame, sum);
            }
            GgrsRequest::LoadGameState { cell, frame } => {
                let _ = frame;
                if let Some(m) = cell.load() {
                    *game = m;
                    stats.rollbacks += 1;
                    current_depth = 0;
                }
            }
            GgrsRequest::AdvanceFrame { inputs } => {
                stats.advanced += 1;
                let newest = stats.advanced as usize == advances;
                if stats.rollbacks > 0 && !newest {
                    stats.resimulated += 1;
                    current_depth += 1;
                    stats.max_depth = stats.max_depth.max(current_depth);
                }
                game.events.clear();
                if inputs.len() <= STACK_INPUT_CAP {
                    for (slot, (k, _)) in stack_keys.iter_mut().zip(inputs.iter()) {
                        *slot = *k;
                    }
                    tick(game, &stack_keys[..inputs.len()], newest);
                } else {
                    overflow_keys.clear();
                    overflow_keys.extend(inputs.iter().map(|(k, _)| *k));
                    tick(game, &overflow_keys, newest);
                }
            }
        }
    }
    stats
}

pub fn run_sync_test(
    game: Match,
    inputs: &[[u32; 2]],
    check_distance: usize,
) -> Result<Rollback, GgrsError> {
    let mut session = SessionBuilder::<Netplay<usize>>::new()
        .with_num_players(2)?
        .with_check_distance(check_distance)
        .start_synctest_session()?;
    let mut rb = Rollback::new(game);
    for f in inputs {
        for (p, &k) in f.iter().enumerate() {
            session.add_local_input(p, k)?;
        }
        let requests = session.advance_frame()?;
        rb.handle(requests);
    }
    Ok(rb)
}

type Wire = Rc<RefCell<VecDeque<(u64, usize, Message)>>>;

pub struct MemorySocket {
    pub id: usize,
    pub latency: u64,
    clock: Rc<RefCell<u64>>,
    wires: Vec<Wire>,
}

impl MemorySocket {
    pub fn network(peers: usize, latency_steps: u64) -> (Vec<MemorySocket>, Rc<RefCell<u64>>) {
        let clock = Rc::new(RefCell::new(0));
        let wires: Vec<Wire> = (0..peers).map(|_| Rc::default()).collect();
        let sockets = (0..peers)
            .map(|id| MemorySocket {
                id,
                latency: latency_steps,
                clock: clock.clone(),
                wires: wires.clone(),
            })
            .collect();
        (sockets, clock)
    }
}

impl NonBlockingSocket<usize> for MemorySocket {
    fn send_to(&mut self, msg: &Message, addr: &usize) {
        let due = *self.clock.borrow() + self.latency;
        if let Some(w) = self.wires.get(*addr) {
            w.borrow_mut().push_back((due, self.id, msg.clone()));
        }
    }

    fn receive_all_messages(&mut self) -> Vec<(usize, Message)> {
        let now = *self.clock.borrow();
        let mut wire = self.wires[self.id].borrow_mut();
        let mut out = Vec::new();
        while wire.front().is_some_and(|(due, _, _)| *due <= now) {
            let (_, from, m) = wire.pop_front().unwrap();
            out.push((from, m));
        }
        out
    }
}
