//! A running fight: fixed 60 Hz simulation, AI/human inputs, events → audio + rumble.
use crate::audio::{Audio, SoundOpts};
use crate::controls::Controls;
use std::cmp::max;
use crate::hud::Hud;
use crate::render::{Gfx, MatchRenderer};
#[path = "session/awakening.rs"] mod awakening;
#[path = "session/tension.rs"] mod tension;
mod shortcut; mod scene_hold; mod grudge; mod street_events; mod ring_input; mod street_input; mod replay_cursor; mod intro_skip; mod training_refill; mod driver; mod pilot_bits; #[cfg(test)] mod arena_tests; #[cfg(test)] mod driver_tests; pub mod debug_ctrl; pub mod dummy; pub mod dummy_tape; pub mod dummy_learn; mod training_snapshot; pub use training_snapshot::TrainingSnapshot;
use crate::stages::Stage;
use crate::ui::Ui;
use crate::vfx::Vfx;
use std::sync::Arc;
use ume_engine::ai::Ai;
use ume_engine::chardef::CharDef;
use ume_engine::common::common_def;
use ume_engine::input::{k, InputSource};
use ume_engine::matchs::{Event, Match};
pub enum Pilot {
    Human(usize),
    Cpu(Ai),
    Dummy(dummy::DummyPlan),
    Replay(Vec<u32>, usize),
}
#[derive(Clone, Default)]
pub struct TeamInfo {
    pub names: [Vec<(String, [u8; 3])>; 2],
    pub idx: [usize; 2],
    pub ko: [Vec<bool>; 2],
    pub simul: bool,
}

pub struct Session {
    pub team: Option<TeamInfo>,
    pub m: Match,
    pub stage: Stage,
    pub r: MatchRenderer,
    pub hud: Hud,
    pub vfx: Vfx,
    pub pilots: Vec<Pilot>,
    pub duo: bool, pub events: Option<Box<crate::story::events::StreetEvents>>,
    pub paused: bool,
    acc: f32,
    pub over: Option<usize>,
    pub over_timer: f32,
    /// last inputs of the human player as (bits, frames held) — shown in training mode (SF6-style input history)
    pub inputs: Vec<(u32, u16)>,
    /// inputs of every root slot for every simulated tick (the data a replay is rebuilt from)
    pub rec: Vec<Vec<u32>>,
    pub is_replay: bool,
    pub auto_skip_intro: bool,
    pub training_infinite: bool,
    flag_sounds: Vec<(u32, i32, bool, bool)>,
    speed: f32,
    /// initial RNG seed of the match (stored in replays so a recorded fight rebuilds identically)
    pub seed: u32,
    tag_last: [Option<usize>; 2], tension_tick: u32, learner: dummy_learn::PlayerModel,
    pub training_snap: Option<TrainingSnapshot>,
    /// Whether the frame data overlay is active in training mode (toggled with F1).
    pub frame_data_overlay: bool,
    /// Frame data from the last move performed, shown in the overlay.
    pub frame_data_last: Option<ume_engine::training_frame::FrameData>,
    /// Tick when the current move started (game_time when move_contact became 1 with move_type 'A').
    pub move_start_tick: Option<i64>,
    /// Which side started the move (0 or 1), for advantage tracking.
    pub move_side: Option<usize>,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub net: Option<crate::netlink::NetLink>,
}


impl Session {
    /// Netplay settings a replay stores; the browser and mobile builds never open a socket.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn netplay_config(&self) -> Option<crate::replays::NetplayConfig> {
        self.net.as_ref().map(|n| n.config.clone())
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    pub fn netplay_config(&self) -> Option<crate::replays::NetplayConfig> {
        None
    }

    /// `teams[side]` = fighters of that side (leader first). Players are added interleaved (P1, P2, P3, P4) so that
    /// `roots()[0]`/`roots()[1]` are always the two team leaders. `life` = leader life ratios (sequence carry-over).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        teams: [Vec<Arc<CharDef>>; 2],
        stage: Stage,
        pilots: Vec<Pilot>,
        training: bool,
        duo: bool,
        simul: bool,
        tag: bool,
        single_round: bool,
        life: [f32; 2],
    ) -> Self {
        let fx = crate::fx_cache::shared();
        let mut m = Match::new(common_def(), Some(fx), stage.info.clone());
        if let crate::stages::StageArt::Mugen(bg) = &stage.art {
            m.bg = Some(ume_engine::stage_bg::BgState::new(bg.stage.clone()));
        }
        m.training = training;
        m.team_simul = simul;
        m.team_tag = tag;
        if single_round {
            m.rounds_to_win = 1;
        }
        // big teams get a zoomed-out field (room to fight); the ground keeps its place in the picture
        let ground_k = if matches!(
            stage.art,
            crate::stages::StageArt::Procedural { .. }
                | crate::stages::StageArt::Illustrated { .. }
        ) {
            stage.info.zoffset / ume_engine::matchs::BASE_H
        } else {
            0.5
        };
        m.set_zoom_for_teams(
            if simul {
                teams[0].len().max(teams[1].len())
            } else {
                1
            },
            ground_k,
        );
        if !training {
            m.intro_ticks = 170;
        }
        let n = teams[0].len().max(teams[1].len());
        let mut slot = 0;
        for k in 0..n {
            for side in 0..2 {
                let Some(d) = teams[side].get(k) else {
                    continue;
                };
                let lv = if let Some(Pilot::Cpu(a)) = pilots.get(slot) {
                    a.level
                } else {
                    0
                };
                // same character on the field twice → alternate palette
                let dup = teams[1 - side].iter().any(|o| o.id == d.id) && side == 1
                    || teams[side][..k].iter().any(|o| o.id == d.id);
                m.add_player(d.clone(), side, lv, if dup { 2 } else { 1 });
                slot += 1;
            }
        }
        m.start_round();
        if !training {
            for f in m.fighters.iter_mut().filter(|f| !f.is_helper && f.def.boss) {
                f.power = 2000.0;
            }
        }
        for side in 0..2 {
            if life[side] < 0.999 {
                if let Some(f) = m
                    .fighters
                    .iter_mut()
                    .find(|f| !f.is_helper && f.side == side)
                {
                    f.life = (f.life_max * life[side]).max(1.0);
                }
            }
        }
        let r = MatchRenderer::new(&stage);
        let mut vfx = Vfx::new();
        vfx.weather = crate::vfx::Weather::for_stage(&stage.info.name);
        let seed = m.rng;
        Session {
            team: None,
            m,
            stage,
            r,
            hud: Hud::new(),
            vfx,
            pilots,
            duo, events: None,
            paused: false,
            acc: 0.0,
            over: None,
            over_timer: 0.0,
            inputs: vec![],
            rec: vec![],
            is_replay: false,
            auto_skip_intro: false,
            training_infinite: false,
            flag_sounds: vec![],
            speed: 1.0,
            seed,
            tag_last: [None; 2], tension_tick: 0, learner: Default::default(),
            training_snap: None,
            frame_data_overlay: false,
            frame_data_last: None,
            move_start_tick: None,
            move_side: None,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            net: None,
        }
    }

    /// Playback speed for replays (1x, 2x, 4x).
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.25, 4.0);
    }
    pub fn speed(&self) -> f32 {
        self.speed
    }
    pub fn training_reset(&mut self) {
        self.m.training_reset();
        self.inputs.clear();
    }
    pub fn set_training_infinite(&mut self, on: bool) {
        self.training_infinite = on && self.m.training;
    }
    pub fn step_frame(&mut self, c: &mut Controls, audio: &mut Audio) {
        self.step_visual(c, audio);
    }

    pub fn apply_rules(&mut self, r: crate::settings::Rules) {
        self.m.rounds_to_win = if r.single_round { 1 } else { r.rounds_to_win };
        self.m.classic_pushbox = r.classic_pushbox; self.m.final_boss = r.final_boss;
        self.m.knockdown = r.knockdown;
        self.speed = r.game_speed.clamp(0.5, 2.0);
        self.m.round_ticks = r.round_ticks;
        self.m.timer = if r.round_ticks > 0 {
            r.round_ticks
        } else {
            99 * 60
        };
        let k = r.life_percent as f32 / 100.0;
        for f in self.m.fighters.iter_mut().filter(|f| !f.is_helper) {
            f.life_max *= k;
            f.life *= k;
        } self.carry_grudge(r.grudge); self.m.seal_fate(r.fate);
    }

    pub fn step(&mut self, c: &mut Controls, audio: &mut Audio) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if self.net.is_some() {
            self.net_step(c, audio);
            return;
        }
        let roots = self.m.root_indices();
        if self.m.team_simul {
            if let Some(cur) = self
                .pilots
                .iter()
                .position(|p| matches!(p, Pilot::Human(0)))
            {
                if roots.get(cur).is_some_and(|&fi| !self.m.fighters[fi].alive) {
                    self.switch_control();
                }
            }
        }
        let (bits, human_bits) = pilot_bits::collect(self, c, &roots);
        if let Some(b) = human_bits {
            crate::hud::training_data::push_input(&mut self.inputs, b, 14);
        }
        self.rec.push(bits.clone());
        self.vfx.pre_tick(&self.m);
        self.m.tick(&bits);
        if self.training_infinite {
            training_refill::refill(&mut self.m);
        }

        // In training mode, compute and store frame data for the overlay.
        // This is done here so we have access to the match state after the tick.
        if self.m.training && self.frame_data_last.is_none() {
            // Look for a fighter with a move in progress (move_type == 'A' and move_contact > 0)
            let mut found_move = false;
            for f in self.m.fighters.iter() {
                if f.move_contact > 0 && f.move_type == 'A' {
                    // If this is the first tick of the move, record the start tick
                    if f.move_contact == 1 {
                        self.move_start_tick = Some(self.m.game_time);
                        self.move_side = Some(f.side);
                    }
                    found_move = true;
                    break;
                }
            }

            // If we have a move start tick and the attacker has recovered, compute frame data
            if let (Some(start_tick), Some(side)) = (self.move_start_tick, self.move_side) {
                let (atk_idx, def_idx) = if side == 0 { (0, 1) } else { (1, 0) };
                let fa = &self.m.fighters[atk_idx];
                let fd = &self.m.fighters[def_idx];

                // Compute frame data values
                // Active frames: the move_contact value shows how many ticks the move has been out
                let active = max(fa.move_contact, 1);
                // Startup: simplification - we don't track input frames separately, use 0
                let startup = 0;
                // Recovery: frames from move start to when attacker recovered (has ctrl)
                let recovery = if fa.ctrl {
                    (self.m.game_time - start_tick) as i32
                } else {
                    0
                };

                // Advantage frames: defender recovery - attacker recovery, measured from contact tick
                // From the advantage tracker: frames = -6 on guard means player has advantage
                // training_frame convention:
                //   block_advantage: positive = opponent at advantage, negative = player at advantage
                //   hit_advantage: positive = player at advantage, negative = opponent at advantage
                // Since frames = -6 means player advantage on guard:
                //   block_advantage = frames (negative = player at advantage ✓)
                //   hit_advantage = -frames (positive = player at advantage ✓)
                let frames = if fd.hit_shake == 0 && fd.ctrl {
                    // Defender has recovered - compute advantage
                    let def_dur = max(self.m.game_time - start_tick, 1) as i32;
                    let atk_dur = if fa.ctrl { max(self.m.game_time - start_tick, 1) as i32 } else { 0 };
                    def_dur - atk_dur
                } else {
                    0
                };
                let block_advantage = frames;
                let hit_advantage = -frames;

                let frame_data = ume_engine::training_frame::FrameData {
                    startup,
                    active,
                    recovery,
                    block_advantage,
                    hit_advantage,
                };

                self.frame_data_last = Some(frame_data);
            }
        }

        self.vfx.human = self.human_ids();
        self.vfx.tick(&self.m); self.step_street_events(); self.vfx.stage_objects(&mut self.m);
        crate::match_stats::observe(&self.m);
        self.drain_events(c, audio);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn net_step(&mut self, c: &mut Controls, audio: &mut Audio) {
        let Some(mut link) = self.net.take() else {
            return;
        };
        let bits = c.player_bits(0, false) & !k::SLOT_MASK | k::PILOT;
        let (vfx, rec) = (&mut self.vfx, &mut self.rec);
        let advanced = link.step(&mut self.m, bits, |m, inputs, newest| {
            if newest {
                rec.push(inputs.to_vec());
                vfx.pre_tick(m);
                m.tick(inputs);
                vfx.tick(m);
            } else {
                m.tick(inputs);
            }
        });
        if link.lost.is_some() && self.over.is_none() {
            self.over = Some(link.local);
        }
        self.net = Some(link);
        if advanced {
            crate::match_stats::observe(&self.m);
            self.drain_events(c, audio);
        }
    }

    fn drain_events(&mut self, c: &mut Controls, audio: &mut Audio) {
        tension::update(&self.m, audio, &mut self.tension_tick);
        for k in std::mem::take(&mut self.vfx.sfx) {
            audio.sfx(k);
        }
        for ev in std::mem::take(&mut self.m.events) {
            self.vfx.event(&ev, &self.m);
            for k in std::mem::take(&mut self.vfx.sfx) {
                audio.sfx(k);
            }
            match ev {
                Event::Sound {
                    def,
                    group,
                    index,
                    own,
                    volume,
                    builtin,
                    channel,
                    owner,
                    pan,
                    looping,
                    freq_mul,
                    low_priority,
                    stop_on_get_hit,
                    stop_on_change_state,
                    loop_start,
                    loop_end,
                    loop_count,
                } => {
                    self.flag_sounds
                        .retain(|(o, ch, _, _)| !(*o == owner && *ch == channel));
                    if stop_on_get_hit || stop_on_change_state {
                        self.flag_sounds.push((
                            owner,
                            channel,
                            stop_on_get_hit,
                            stop_on_change_state,
                        ));
                    }
                    let mut played = false;
                    if let (true, Some(d)) = (own, def.as_ref()) {
                        if let Some(w) = d.sounds.get(&(group, index)) {
                            audio.sample(
                                &d.id,
                                group,
                                index,
                                Some(w),
                                SoundOpts {
                                    volume,
                                    pan,
                                    owner,
                                    channel,
                                    looping,
                                    rate: freq_mul,
                                    low_priority,
                                    loop_start,
                                    loop_end,
                                    loop_count,
                                },
                            );
                            played = true;
                        }
                    }
                    if !played {
                        let kind = builtin.unwrap_or(match group {
                            5 => {
                                match index {
                                    0 => "hitlight",
                                    1 => "hit",
                                    2..=3 => "hitheavy",
                                    _ => "burst",
                                }
                            }
                            6 => "guard",
                            7 => "land",
                            _ => {
                                if index >= 2 {
                                    "swingh"
                                } else {
                                    "swing"
                                }
                            }
                        });
                        if group >= 0 || builtin.is_some() {
                            audio.sfx_at(kind, pan);
                        }
                    }
                }
                Event::StateChange { fighter } => {
                    crate::voice::on_state_change(&self.m, audio, fighter);
                    Self::stop_flagged(&mut self.flag_sounds, audio, fighter, false)
                }
                Event::Hit {
                    damage,
                    guarded,
                    heavy,
                    attacker,
                    defender,
                    ..
                } => {
                    let roots = self.m.root_indices();
                    let (attacker_side, defender_side) = (attacker, defender);
                    let tag = self.m.team_tag;
                    let human = |fi: usize, p: &[Pilot]| {
                        roots
                            .iter()
                            .position(|&r| r == fi)
                            .map(|sl| {
                                if tag {
                                    self.m.fighters[fi].side.min(1)
                                } else {
                                    sl
                                }
                            })
                            .and_then(|sl| match p.get(sl) {
                                Some(Pilot::Human(slot)) => Some(*slot),
                                _ => None,
                            })
                    };
                    let mag = (damage / 120.0).clamp(0.15, 1.0);
                    if let Some(sl) = human(defender_side, &self.pilots) {
                        if guarded {
                            c.rumble(sl, 0.0, 0.35, 70);
                        } else {
                            c.rumble(sl, mag, (mag + 0.2).min(1.0), if heavy { 220 } else { 120 });
                        }
                    }
                    if let Some(sl) = human(attacker_side, &self.pilots) {
                        c.rumble(sl, 0.0, if guarded { 0.15 } else { mag * 0.6 }, 60);
                    }
                    let hit_id = self.m.fighters[defender].id;
                    Self::stop_flagged(&mut self.flag_sounds, audio, hit_id, true);
                }
                Event::PerfectGuard { side, .. } => {
                    if let Some(Pilot::Human(sl)) = self.pilots.get(side) {
                        c.rumble(*sl, 0.0, 0.45, 90);
                    }
                }
                Event::Super { side, .. } => {
                    audio.sfx("super");
                    for (s, p) in self.pilots.iter().enumerate() {
                        if let Pilot::Human(sl) = p {
                            c.rumble(*sl, if s == side { 0.6 } else { 0.3 }, 0.6, 400);
                        }
                    }
                }
                Event::Ko { silent, .. } => {
                    if !silent {
                        audio.sfx("ko");
                    }
                    for p in &self.pilots {
                        if let Pilot::Human(sl) = p {
                            c.rumble(*sl, 1.0, 1.0, 700);
                        }
                    }
                }
                Event::Rumble {
                    fighter,
                    strong,
                    weak,
                    ms,
                } => {
                    let roots = self.m.root_indices();
                    let tag = self.m.team_tag;
                    let slot_of = |k: usize| {
                        if tag {
                            self.m.fighters[roots[k]].side.min(1)
                        } else {
                            k
                        }
                    };
                    if let Some(Pilot::Human(sl)) = roots
                        .iter()
                        .position(|&r| self.m.fighters[r].id == fighter)
                        .and_then(|k| self.pilots.get(slot_of(k)))
                    {
                        c.rumble(*sl, strong, weak, ms);
                    }
                }
                Event::MatchOver(w) => {
                    self.over = Some(w);
                }
                Event::StopSound { owner, channel } => audio.stop(owner, channel),
                Event::Transform { fighter } => awakening::play_sound(&self.m, audio, fighter),
                Event::SoundPan {
                    owner,
                    channel,
                    pan,
                } => audio.pan(owner, channel, pan),
                Event::SoundLoop {
                    owner,
                    channel,
                    start,
                    end,
                } => audio.set_loop(owner, channel, start, end, 0),
                Event::SoundVolume {
                    owner,
                    channel,
                    volume,
                } => audio.set_volume(owner, channel, volume),
                Event::Bgm(action) => audio.queue_bgm(action),
                Event::Tag { .. } => audio.sfx("select"),
                Event::Fight => audio.sfx("fight"),
                Event::RoundStart(_) => audio.sfx("round"),
                Event::RoundEnd(w) if w >= 0 => audio.sfx("win"),
                _ => {}
            }
        }
    }

    /// Root fighter a pilot slot controls right now: its own, or in tag mode the side's active member.
    fn stop_flagged(
        list: &mut Vec<(u32, i32, bool, bool)>,
        audio: &mut Audio,
        owner: u32,
        on_hit: bool,
    ) {
        list.retain(|(o, ch, hit, state)| {
            let stop = *o == owner && if on_hit { *hit } else { *state };
            if stop {
                audio.stop(*o, *ch);
            }
            !stop
        });
    }
    fn pilot_fighter(&self, slot: usize, roots: &[usize]) -> Option<usize> {
        let own = *roots.get(slot)?;
        if self.m.team_tag && slot < 2 && !matches!(self.pilots[slot], Pilot::Replay(..)) {
            return self.m.tag_active(self.m.fighters[own].side).or(Some(own));
        }
        Some(own)
    }

    fn cpu_wants_tag(m: &Match, fi: usize) -> bool {
        if !m.tag_ready(fi) {
            return false;
        }
        let ratio = |i: usize| m.fighters[i].life / m.fighters[i].life_max.max(1.0);
        m.tag_next_alive(fi)
            .is_some_and(|to| ratio(fi) < 0.3 && ratio(to) > ratio(fi) + 0.25)
    }

    /// Ids of the root fighters currently driven by a human (the P1 fighter you control, P2 in versus).
    pub fn human_ids(&self) -> Vec<u32> {
        let roots = self.m.root_indices();
        self.pilots
            .iter()
            .enumerate()
            .filter(|(_, p)| matches!(p, Pilot::Human(_)))
            .filter_map(|(slot, _)| {
                self.pilot_fighter(slot, &roots)
                    .map(|fi| self.m.fighters[fi].id)
            })
            .collect()
    }
    pub fn cpu_ids(&self) -> Vec<u32> {
        let roots = self.m.root_indices();
        self.pilots
            .iter()
            .enumerate()
            .filter(|(_, p)| matches!(p, Pilot::Cpu(_)))
            .filter_map(|(slot, _)| {
                self.pilot_fighter(slot, &roots)
                    .map(|fi| self.m.fighters[fi].id)
            })
            .collect()
    }
    /// Parallel teams: hand your controller to the next living teammate (Tab / automatically when yours falls).
    pub fn switch_control(&mut self) {
        let roots = self.m.root_indices();
        let Some(cur) = self
            .pilots
            .iter()
            .position(|p| matches!(p, Pilot::Human(0)))
        else {
            return;
        };
        let side = self.m.fighters[roots[cur]].side;
        let mates: Vec<usize> = (0..roots.len())
            .filter(|&sl| self.m.fighters[roots[sl]].side == side)
            .collect();
        let at = mates.iter().position(|&sl| sl == cur).unwrap_or(0);
        for k in 1..mates.len() {
            let cand = mates[(at + k) % mates.len()];
            if self.m.fighters[roots[cand]].alive && cand < self.pilots.len() {
                self.pilots.swap(cur, cand);
                // the AI that used to drive the new fighter now drives the old one: drop its cached per-character data
                if let Pilot::Cpu(a) = &mut self.pilots[cur] {
                    a.reset();
                }
                return;
            }
        }
    }

    /// Watch mode: let the player jump in as P1, or hand control back to the CPU.
    /// Returns `true` when P1 is now human-controlled.
    pub fn toggle_watch_control(&mut self, level: i32) -> bool {
        if self.pilots.len() != 2 || self.m.team_simul || self.m.team_tag {
            return self.pilots.iter().any(|p| matches!(p, Pilot::Human(0)));
        }
        let roots = self.m.root_indices();
        let Some(p1_slot) = roots
            .iter()
            .position(|&fi| self.m.fighters[fi].side == 0)
        else {
            return false;
        };
        match &self.pilots[p1_slot] {
            Pilot::Human(0) => {
                self.pilots[p1_slot] = Pilot::Cpu(Ai::new(level, 11));
                false
            }
            Pilot::Cpu(_) => {
                self.pilots[p1_slot] = Pilot::Human(0);
                true
            }
            _ => self.pilots.iter().any(|p| matches!(p, Pilot::Human(0))),
        }
    }

    /// One simulation tick plus its visual effects update (used by the screenshot tour).
    pub fn step_visual(&mut self, c: &mut Controls, audio: &mut Audio) {
        self.step(c, audio);
        self.vfx.update(1.0 / 60.0);
    }

    /// Advance in real time (fixed step).
    pub fn update(&mut self, dt: f32, c: &mut Controls, audio: &mut Audio) {
        if self.paused || (self.r.debug && debug_ctrl::frozen()) {
            return;
        }
        self.vfx.scenes.open = self.scenes_allowed();
        self.vfx.update(dt * if self.r.debug { debug_ctrl::speed_mul() } else { 1.0 });
        if self.held_by_scene(c, audio) { return; }
        self.acc += dt.min(0.1) * self.vfx.time_scale() * self.speed * if self.r.debug { debug_ctrl::speed_mul() } else { 1.0 };
        let step = 1.0 / 60.0;
        let mut n = 0;
        while self.acc >= step - 1e-4 && n < 5 {
            self.step(c, audio);
            self.acc -= step;
            n += 1;
            if self.vfx.scenes.playing() { self.acc = 0.0; }
        }
        if n == 5 {
            self.acc = 0.0;
        }
        // pull the music down under supers and the KO slow-motion so the effects punch through
        audio.duck = if self.m.global_asserts & ume_engine::flags::gsf::NOMUSIC != 0 {
            0.0
        } else if self.m.pause.as_ref().is_some_and(|p| p.is_super) || self.vfx.slow_t > 0.0 {
            0.28
        } else {
            1.0
        };
        if self.over.is_some() {
            self.over_timer += dt;
        }
    }
    pub fn draw(&mut self, g: &mut Gfx, ui: &Ui) {
        self.r.human = self.human_ids(); self.stage.join_late_frames();
        g.post.begin();
        let camera_gain = if crate::tweaks::current().reduce_motion { 0.0 } else { g.fx_gain };
        let resting = self.vfx.shot.travel(&mut self.m, camera_gain);
        let p = self.r.draw(g, &self.m, &self.stage, &mut self.vfx, ui);
        self.m.camera.x = resting;
        g.post.end(&p, ui.t);
        crate::cinematic::draw_curtain(&self.m);
        if self.hud.hidden { return; }
        let human = self.human_ids();
        self.hud.replay = self.is_replay; self.hud.heads = self.vfx.comic.heads(ui, &self.m); self.hud.comic = self.vfx.comic.on.then_some(self.hud.heads);
        self.hud.paused = self.paused;
        self.hud.inputs = if self.m.training { self.inputs.clone() } else { vec![] };
        self.vfx.draw_cinema_bars(ui);
        let cpu = self.cpu_ids();
        let dummy = self.dummy_plan();
        self.hud.draw(ui, g, &self.m, ui.t, self.team.as_ref(), &human, &cpu, dummy, self.training_infinite);
        crate::hud::opacity::hud(|| crate::power_arena::minimap(ui, &self.m, &human));
        self.hud.draw_kill_feed(ui, &self.m);
        if !self.paused && !self.vfx.draw_scene(ui, g) { self.vfx.draw_cutin(ui, g, &self.m); self.vfx.draw_banners(ui); }
    }
}
