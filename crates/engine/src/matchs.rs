//! Match simulation: round flow, state machine driver, collision/hit system, entities, camera.
use crate::chardef::{Box4, CharDef, Controller, Source};
use crate::expr::{truthy, Expr};
use crate::fighter::*;
use crate::flags::gsf;
use crate::triggers::Ctx;
use std::cell::{Cell, RefCell};
use std::sync::Arc;

pub const DEFAULT_SEED: u32 = 0x2545_f491;

mod spawn;
pub(crate) use spawn::cast_shadow;
use spawn::ExplodAnchor;
pub use spawn::STAGE_SHADOW;
mod arena_layout;
pub use arena_layout::{ArenaLayout, ArenaPlatform, BOSS_ARENA_HALF_WIDTH};
mod boss;
pub use boss::{
    BossRules, BOSS_ATTACK_FACTOR, BOSS_LIFE_FACTOR, BOSS_MIN_TILES, BOSS_SPEED_FACTOR,
    BOSS_SQUAD_MAX,
};
mod fury;
pub use fury::FURY_GAIN;
mod fate;
mod possession;
pub use fate::{Edge, FateRule, Oaths, OATH_LIFE, OATH_SHIELD};
mod arcade_boss;
pub use arcade_boss::{bars_left, ARCADE_BOSS_BARS};
mod grudge;
mod grudge_moves;
pub use grudge::{
    Grudge, GrudgeRule, Technique, ENGINE_STATE_GRUDGE, GRUDGE_LEVELS, GRUDGE_WINDUP, TECHNIQUES,
};
pub use grudge_moves::GRUDGE_KIND;
mod boss_stun;
pub use boss_stun::{boss_bars, BOSS_STUN_TICKS, ENGINE_STATE_BOSS_STUN};
mod boss_phase;
pub use boss_phase::{
    boss_phase_for, BOSS_FINAL_LIFE, BOSS_FINAL_SPEED, BOSS_RAGE_ATTACK, BOSS_RAGE_LIFE,
};
mod elixir;
pub use elixir::{Elixir, ELIXIR_LIFE_FACTOR};
mod boss_bean;
pub use boss_bean::{BEAN_RESPAWN_TICKS, BEAN_SPOTS};
mod swarm;
pub use swarm::{arena_tiles, Swarm, ARENA_MAP_SCALE, SWARM_MAX_TOTAL};
mod duel;
mod factions;
pub use factions::ARENA_MAX_TEAMS;
mod ring_out;
pub use ring_out::{launch_scale, RING_OUT_MAX_LAUNCH};
mod power_arena;
pub use power_arena::{
    ARENA_HALF_WIDTH, ARENA_P1_SPAWN_X, ARENA_P2_SPAWN_X, ENGINE_STATE_ARENA_EXIT,
};
mod power_platforms;
pub use power_platforms::{ARENA_PLATFORMS, ARENA_TIER};
mod air_dash;
mod armor;
mod award;
mod beam_clash;
mod bounds;
mod clash;
pub use beam_clash::{BeamClash, BEAM_CLASH_TICKS, BEAM_MASH, BEAM_WIN};
mod forms;
mod linked_form;
pub(crate) use forms::LEGACY_COST as LEGACY_FORM_COST;
mod guard;
mod knockdown;
mod wheel_wish;
pub use knockdown::{KnockdownRule, KnockdownScope, DEFAULT_KNOCKDOWN_PRESET, KNOCKDOWN_PRESETS};
mod tally;
pub use tally::BoutTally;
mod minus4;
mod priority;
mod telemetry;
pub use telemetry::ComboTelemetry;
mod budget;
mod types;
pub use budget::MAX_HELPERS;
mod captive;
mod crowd;
mod lost_helpers;
mod round_camera;
mod side_pick;
mod unleash;
mod walk;
pub use side_pick::Aim;
mod round_reset;
mod session;
pub use session::Session;
mod ordeal;
pub use ordeal::{
    is_physical, Battery, Beam, Bell, Bloom, Chandelier, Court, Duel, Eye, Fire, Glint, Globe, Gun,
    Hearth, Lamp, Mirage, Mirror, Moon, Nature, Ordeal, OrdealEvent, Peril, PerilKind, Pillar,
    Rite, Shot, Shrine, Toll, Tree, BEAM_HALF, BELL_REST, BELL_STEP, BLADE_ROOF, CHANDELIER_FALL,
    CHANDELIER_REST, CHANDELIER_STEP, CLARITY_TICKS, CRACK_TICKS, DULL_TICKS, EYE_HALF, FIRE_STEP,
    FLAYED, FROZEN_TICKS, FUSE_TICKS, GLOBE_REACH, GLOBE_TICKS, GUN_STEP, HEAT_FULL, IMAGE_STEP,
    KINDLED, LAMP_REST, LAMP_STEP, MANTLE, MAX_BEAMS, MAX_CHANDELIERS, MAX_GUARDS, MAX_IMAGES,
    MAX_PERILS, MAX_TREES, MIRROR_STEP, MOON_HITS, NUMB, ORDEAL_HALF, ORDER_TICKS, PARRY_TICKS,
    PILLAR_HEALTH, PILLAR_SHAKE, PILLAR_STEP, RAY_HEIGHT, RELOAD_TICKS, ROD_STEP, SHOT_HIGH,
    SNUFFED_TICKS, STORM_HITS, TOLL_REST, TREE_REST, TREE_STEP, VEIL, VENT_STEP, WAKE_TICKS,
};
pub use types::*;

#[derive(Clone)]
pub struct Match {
    pub fighters: Vec<Fighter>,
    pub explods: Vec<Explod>,
    pub projectiles: Vec<Projectile>,
    pub common: Arc<CharDef>,
    pub fx: Option<Arc<CharDef>>,
    pub stage: StageInfo,
    pub camera: V2,
    pub camera_target_y: f32,
    pub sky_lift: f32,
    pub zoom_request: Option<crate::camera::ZoomRequest>,
    pub warnings: Vec<String>,
    pub view_w: f32,
    pub view_h: f32,
    /// Zoom-out for big teams: the play field is `zoom` × the base 426×240 view (so 5v5 has room to fight). Driven by `update_camera`
    /// between `zoom_min` (formation size) and `zoom_max`, depending on how far apart the fighters are.
    pub zoom: f32,
    pub zoom_min: f32,
    pub zoom_max: f32,
    /// where the ground sits in the zoomed view: `zoffset0 + (view_h - 240) * ground_k`
    pub zoffset0: f32,
    pub ground_k: f32,
    pub game_time: i64,
    pub bg_time: i64,
    pub round_state: i32,
    pub round_no: i32,
    pub round_time: i32,
    pub session: Session,
    /// side that landed the first hit of the round (None until someone connects)
    pub first_attack: Option<usize>,
    /// Simultaneous 2v2 ("simul"): a team loses the round only when all its members are KO'd.
    pub team_simul: bool,
    pub power_arena: bool,
    pub arena_half: f32,
    pub swarm: Option<Swarm>,
    pub elixir: Option<Elixir>,
    pub boss: Option<BossRules>,
    pub ordeal: Option<Ordeal>,
    pub opening_form: u8,
    pub final_boss: bool,
    pub oaths: Oaths,
    pub grudge: Option<Grudge>,
    pub beam_clash: Option<BeamClash>,
    pub ring_out: bool,
    pub team_tag: bool,
    pub lanes: crate::lane::LaneRules,
    pub ring3d: Option<crate::ring3d::Ring3d>,
    pub objects: crate::stage_objects::StageObjects,
    /// MUGEN-style pushbox: an attacking fighter does not get pushed back by the defender; off = symmetric split.
    pub classic_pushbox: bool,
    pub knockdown: KnockdownRule,
    pub mutators: crate::mutators::Mutators,
    pub tag_cooldown: [i32; 2],
    pub tag_cooldown_max: i32,
    pub tag_cancel_window: i32,
    pub tag_ko_timer: [i32; 2],
    pub team_turns: bool,
    pub team_size: [usize; 2],
    pub team_member: [usize; 2],
    pub team_lead: [String; 2],
    /// how many times an attacker was pushed back because the defender was cornered (diagnostics / tests)
    pub corner_pushes: u32,
    /// extra ticks the first round waits before "FIGHT!" so the fighters can face off / trade lines (0 = none)
    pub intro_ticks: i32,
    pub intro_skipped: bool,
    pub won_by_ko: bool,
    pub finish_window: i32,
    pub timer: i32,
    pub round_ticks: i32,
    pub wins: [i32; 2],
    pub rounds_to_win: i32,
    pub winner_side: i32,
    pub match_over: bool,
    pub training: bool,
    pub global_asserts: u32,
    pub pause: Option<PauseState>,
    pub shake_time: i32,
    pub shake_ampl: f32,
    pub shake_freq: f32,
    pub shake_phase: f32,
    pub shake_elapsed: i32,
    pub shake_dir: u8,
    pub flash: Option<(i32, [f32; 4])>,
    pub bg: Option<crate::stage_bg::BgState>,
    pub all_palfx: Option<PalFx>,
    pub bg_palfx: Option<PalFx>,
    pub slow_mo: i32,
    pub events: Vec<Event>,
    pub tally: BoutTally,
    pub texts: Vec<crate::ikemen::TextItem>,
    pub team_maps: [crate::ikemen::MapStore; 2],
    pub console: crate::sctrl::console::ConsoleLog,
    pub restart_pending: bool,
    pub announce: Option<Announce>,
    pub rng: u32,
    pub rand_state: Cell<u32>,
    pub next_id: u32,
    pub assigns: RefCell<Vec<(usize, AssignKind, i32, f64)>>,
    pub tick_ids: Vec<u32>,
    pub scratch_c1: Vec<Box4>,
    pub scratch_c2: Vec<Box4>,
}

impl Match {
    pub fn new(common: Arc<CharDef>, fx: Option<Arc<CharDef>>, stage: StageInfo) -> Self {
        Match {
            fighters: vec![],
            explods: vec![],
            projectiles: vec![],
            common,
            fx,
            stage,
            camera: V2::default(),
            camera_target_y: 0.0,
            sky_lift: 0.0,
            zoom_request: None,
            warnings: vec![],
            view_w: BASE_W,
            view_h: BASE_H,
            zoom: 1.0,
            zoom_min: 1.0,
            zoom_max: 1.0,
            zoffset0: 0.0,
            ground_k: 0.5,
            power_arena: false,
            arena_half: ARENA_HALF_WIDTH,
            swarm: None,
            elixir: None,
            boss: None,
            ordeal: None,
            opening_form: 0,
            final_boss: false,
            oaths: Oaths::default(),
            grudge: None,
            beam_clash: None,
            ring_out: false,
            team_simul: false,
            team_tag: false,
            lanes: Default::default(),
            ring3d: None,
            objects: Default::default(),
            classic_pushbox: true,
            knockdown: KnockdownRule::default(),
            mutators: Default::default(),
            tag_cooldown: [0; 2],
            tag_cooldown_max: crate::tag::DEFAULT_COOLDOWN,
            tag_cancel_window: crate::tag::DEFAULT_CANCEL_WINDOW,
            tag_ko_timer: [0; 2],
            team_turns: false,
            team_size: [0, 0],
            team_member: [0, 0],
            team_lead: [String::new(), String::new()],
            won_by_ko: false,
            finish_window: 0,
            corner_pushes: 0,
            intro_ticks: 0,
            intro_skipped: false,
            game_time: 0,
            bg_time: 0,
            round_state: 0,
            round_no: 1,
            round_time: 0,
            session: Session::default(),
            first_attack: None,
            timer: 99 * 60,
            round_ticks: 99 * 60,
            wins: [0, 0],
            rounds_to_win: 2,
            winner_side: -1,
            match_over: false,
            training: false,
            global_asserts: 0,
            pause: None,
            shake_time: 0,
            shake_ampl: 0.0,
            shake_freq: 60.0,
            shake_phase: 0.0,
            shake_elapsed: 0,
            shake_dir: 0,
            flash: None,
            all_palfx: None,
            bg_palfx: None,
            bg: None,
            slow_mo: 0,
            events: vec![],
            tally: BoutTally::default(),
            texts: vec![],
            team_maps: Default::default(),
            console: Default::default(),
            restart_pending: false,
            announce: None,
            rng: DEFAULT_SEED,
            rand_state: Cell::new(DEFAULT_SEED),
            next_id: 56,
            assigns: RefCell::new(vec![]),
            tick_ids: vec![],
            scratch_c1: Vec::with_capacity(16),
            scratch_c2: Vec::with_capacity(16),
        }
    }
    pub fn next_random(&self) -> u32 {
        let mut x = self.rand_state.get();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rand_state.set(x);
        x
    }
    pub fn random(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x as f32 / 4294967296.0
    }
    pub fn add_player(
        &mut self,
        def: Arc<CharDef>,
        side: usize,
        ai_level: i32,
        pal_no: i32,
    ) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let n = self.roots().count() + 1;
        def.dash_states();
        let mut f = Fighter::new(id, def, side, n);
        f.ai_level = ai_level;
        f.pal_no = pal_no;
        self.fighters.push(f);
        self.fighters.len() - 1
    }
    pub fn roots(&self) -> impl Iterator<Item = &Fighter> {
        self.fighters.iter().filter(|f| !f.is_helper)
    }
    pub fn team_mode(&self) -> TeamMode {
        if self.team_tag {
            TeamMode::Tag
        } else if self.team_simul {
            TeamMode::Simul
        } else if self.team_turns {
            TeamMode::Turns
        } else {
            TeamMode::Single
        }
    }
    fn root_of(&self, i: usize) -> usize {
        if self.fighters[i].is_helper {
            self.idx(self.fighters[i].root).unwrap_or(i)
        } else {
            i
        }
    }
    pub fn team_size_of(&self, side: usize) -> usize {
        if self.team_size[side.min(1)] > 0 {
            self.team_size[side.min(1)]
        } else {
            self.roots().filter(|r| r.side == side).count()
        }
    }
    pub fn num_players(&self) -> usize {
        self.team_size_of(0) + self.team_size_of(1)
    }
    pub fn member_no(&self, i: usize) -> usize {
        let r = self.root_of(i);
        let side = self.fighters[r].side;
        if self.team_turns {
            return self.team_member[side.min(1)] + 1;
        }
        self.roots()
            .filter(|o| o.side == side)
            .position(|o| o.id == self.fighters[r].id)
            .map_or(1, |p| p + 1)
    }
    pub fn slot_no(&self, i: usize) -> usize {
        let r = self.root_of(i);
        if self.team_turns {
            return self.team_member[self.fighters[r].side.min(1)] * 2
                + self.fighters[r].side.min(1)
                + 1;
        }
        self.fighters[r].player_no
    }
    pub fn team_leader_no(&self, side: usize) -> usize {
        if self.team_turns {
            return side.min(1) + 1;
        }
        self.fighters
            .iter()
            .position(|f| !f.is_helper && !f.destroyed && f.side == side)
            .map_or(0, |k| self.slot_no(k))
    }
    pub fn team_leader(&self, side: usize) -> Option<String> {
        if let Some(n) = self.team_lead.get(side).filter(|n| !n.is_empty()) {
            return Some(n.to_uppercase());
        }
        let mut members = self.roots().filter(|f| f.side == side);
        let first = members.next()?;
        members.next().map(|_| {
            first
                .def
                .display_name
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_uppercase()
        })
    }
    pub fn winner_text(&self, side: usize) -> String {
        if let Some(lead) = self.team_leader(side) {
            return format!("TEAM {lead} WINS");
        }
        self.roots()
            .find(|f| f.side == side)
            .map(|f| format!("{} WINS", f.def.display_name.to_uppercase()))
            .unwrap_or_else(|| "DRAW".into())
    }
    pub fn root_index_buf(&self) -> ([usize; MAX_ROOTS], usize) {
        let mut buf = [0usize; MAX_ROOTS];
        let mut n = 0;
        for (i, f) in self.fighters.iter().enumerate() {
            if !f.is_helper && n < buf.len() {
                buf[n] = i;
                n += 1;
            }
        }
        (buf, n)
    }
    /// Deterministic hash of the whole simulation state, used by replay round-trip tests and desync reports.
    pub fn checksum(&self) -> u64 {
        fn mix(h: &mut u64, v: u64) {
            *h ^= v;
            *h = h.wrapping_mul(0x100_0000_01b3);
        }
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in [
            self.game_time as u64,
            self.timer as u64,
            self.round_no as u64,
            self.round_state as u64,
            self.winner_side as u64,
            self.wins[0] as u64,
            self.wins[1] as u64,
            self.next_id as u64,
            self.rand_state.get() as u64,
        ] {
            mix(&mut h, v);
        }
        for v in [
            self.tally.perfect_guards[0],
            self.tally.perfect_guards[1],
            self.tally.specials[0],
            self.tally.specials[1],
            self.tally.supers[0],
            self.tally.supers[1],
        ] {
            mix(&mut h, v as u64);
        }
        for f in &self.fighters {
            for v in [
                f.id as u64,
                f.life.to_bits() as u64,
                f.life_max.to_bits() as u64,
                f.pos.x.to_bits() as u64,
                f.pos.y.to_bits() as u64,
                f.vel.x.to_bits() as u64,
                f.vel.y.to_bits() as u64,
                f.power.to_bits() as u64,
                f.state_no as u64,
                f.state_time as u64,
                f.facing.to_bits() as u64,
                f.ctrl as u64,
                f.move_type as u64,
                f.state_type as u64,
                f.combo_count as u64,
                f.combo_damage.to_bits() as u64,
            ] {
                mix(&mut h, v);
            }
        }
        h
    }

    pub fn root_indices(&self) -> Vec<usize> {
        (0..self.fighters.len())
            .filter(|&i| !self.fighters[i].is_helper)
            .collect()
    }
    pub fn idx(&self, id: u32) -> Option<usize> {
        self.fighters
            .iter()
            .position(|f| f.id == id && !f.destroyed)
    }
    #[inline]
    pub fn idx_hint(&self, id: u32, hint: usize) -> Option<usize> {
        if let Some(f) = self.fighters.get(hint) {
            if f.id == id && !f.destroyed {
                return Some(hint);
            }
        }
        self.idx(id)
    }
    pub fn enemy(&self, i: usize, n: usize) -> Option<usize> {
        let me = &self.fighters[i];
        if n == 0 {
            if let Some(picked) = me.aim.foe.and_then(|id| self.idx(id)) {
                return Some(picked);
            }
            return self
                .fighters
                .iter()
                .enumerate()
                .filter(|(_, f)| !f.is_helper && f.faction != me.faction && !f.destroyed)
                .min_by(|(_, a), (_, b)| {
                    (a.ikemen.standby, !a.alive)
                        .cmp(&(b.ikemen.standby, !b.alive))
                        .then_with(|| {
                            (a.pos.x - me.pos.x)
                                .abs()
                                .total_cmp(&(b.pos.x - me.pos.x).abs())
                        })
                })
                .map(|(j, _)| j);
        }
        let mut buf = [0usize; MAX_ROOTS];
        let mut len = 0;
        for (j, f) in self.fighters.iter().enumerate() {
            if f.is_helper || f.faction == me.faction || f.destroyed || f.ikemen.standby {
                continue;
            }
            if len == buf.len() {
                break;
            }
            buf[len] = j;
            len += 1;
        }
        let list = &mut buf[..len];
        if n >= len {
            return None;
        }
        Some(
            *list
                .select_nth_unstable_by(n, |&a, &b| {
                    (!self.fighters[a].alive)
                        .cmp(&!self.fighters[b].alive)
                        .then_with(|| {
                            (self.fighters[a].pos.x - me.pos.x)
                                .abs()
                                .total_cmp(&(self.fighters[b].pos.x - me.pos.x).abs())
                        })
                        .then(a.cmp(&b))
                })
                .1,
        )
    }
    pub fn partner(&self, i: usize, n: usize) -> Option<usize> {
        let side = self.fighters[i].side;
        (0..self.fighters.len())
            .filter(|&j| {
                j != i
                    && self.fighters[j].side == side
                    && !self.fighters[j].is_helper
                    && !self.fighters[j].destroyed
            })
            .nth(n)
    }
    pub fn ground_y(&self) -> f32 {
        self.stage.zoffset
    }

    // ---------------------------------------------------------------- evaluation helpers
    pub fn ev(&self, i: usize, e: &Expr) -> f64 {
        e.eval(&Ctx::new(self, i))
    }
    #[inline]
    pub fn num_opt(&self, i: usize, sc: &Controller, k: &str, idx: usize) -> Option<f64> {
        let p = sc.param(k)?;
        let e = p.exprs.get(idx)?;
        let v = self.ev(i, e);
        if v.is_nan() {
            None
        } else {
            Some(v)
        }
    }
    #[inline]
    pub fn num(&self, i: usize, sc: &Controller, k: &str, d: f64, idx: usize) -> f64 {
        match sc.param(k).and_then(|p| p.exprs.get(idx)) {
            Some(e) => {
                let v = e.eval(&Ctx::new(self, i));
                if !v.is_nan() {
                    v
                } else {
                    d
                }
            }
            None => d,
        }
    }
    fn apply_assigns(&mut self) {
        if self.assigns.get_mut().is_empty() {
            return;
        }
        for (i, kind, idx, v) in self.assigns.get_mut().drain(..) {
            let Some(f) = self.fighters.get_mut(i) else {
                continue;
            };
            let u = idx as usize;
            match kind {
                AssignKind::Var if u < 60 => f.vars[u] = v as i32,
                AssignKind::FVar if u < 40 => f.fvars[u] = v,
                AssignKind::SysVar if u < 5 => f.sysvars[u] = v as i32,
                AssignKind::SysFVar if u < 5 => f.sysfvars[u] = v,
                _ => {}
            }
        }
    }

    // ---------------------------------------------------------------- state machine
    /// States the engine drives on its own (face-off, awakening) live in a private range and are always resolved from
    /// the built-in common definition: M.U.G.E.N. characters own 190-199, so sharing those numbers made a fighter run
    /// its own intro/move at round start.
    pub fn change_engine_state(&mut self, i: usize, no: i32) {
        let common = self.common.clone();
        self.change_state(i, no, common);
    }
    pub fn change_state(&mut self, i: usize, no: i32, owner: Arc<CharDef>) {
        let (no, owner) = self.existing_state(i, no, owner);
        {
            let f = &mut self.fighters[i];
            f.prev_state_no = f.state_no;
            f.prev_state_type = f.state_type;
            f.prev_move_type = f.move_type;
            if f.state_no != no {
                self.events.push(Event::StateChange { fighter: f.id });
            }
            f.state_no = no;
            f.ikemen.dizzy = f.ikemen.dizzy && no == 5300;
            f.ikemen.guard_break = f.ikemen.guard_break && no == 5400;
            if Arc::ptr_eq(&owner, &f.def) || Arc::ptr_eq(&owner, &self.common) {
                f.state_giver = None;
            }
            f.st_def = owner.clone();
            f.state_time = 0;
            f.state_pending = true;
            f.persist.clear();
        }
        self.tally_move_start(i, no);
        let fallback;
        let sd = if let Some(s) = owner.states.get(&no) {
            s
        } else {
            fallback = self.common.clone();
            match fallback.states.get(&no) {
                Some(s) => s,
                None => return,
            }
        };
        let kind = |k: &str| {
            sd.param(k)
                .map(|p| p.raw.trim().chars().next().map(|c| c.to_ascii_uppercase()))
        };
        let ev = |m: &Match, k: &str, idx: usize| {
            sd.param(k)
                .and_then(|p| p.exprs.get(idx))
                .map(|e| m.ev(i, e))
        };
        {
            let f = &mut self.fighters[i];
            match kind("type") {
                Some(Some(c)) if c != 'U' => f.state_type = c,
                None => f.state_type = 'S',
                _ => {}
            }
            match kind("movetype") {
                Some(Some(c)) if c != 'U' => f.move_type = c,
                None => f.move_type = 'I',
                _ => {}
            }
            match kind("physics") {
                Some(Some(c)) if c != 'U' => f.physics = c,
                None => f.physics = 'N',
                _ => {}
            }
        }
        let anim = ev(self, "anim", 0);
        if let Some(a) = anim {
            self.fighters[i].change_anim_own(a as i32, 1);
        } else if self.fighters[i].state_giver.is_none() {
            self.fighters[i].ensure_own_anim();
        }
        let vx = ev(self, "velset", 0);
        let vy = ev(self, "velset", 1);
        let ctrl = ev(self, "ctrl", 0);
        let pa = ev(self, "poweradd", 0);
        let sp = ev(self, "sprpriority", 0);
        let fp = ev(self, "facep2", 0);
        let hdp = ev(self, "hitdefpersist", 0).unwrap_or(0.0);
        let mhp = ev(self, "movehitpersist", 0).unwrap_or(0.0);
        let hcp = ev(self, "hitcountpersist", 0).unwrap_or(0.0);
        if fp.is_some_and(|v| v != 0.0) {
            self.face_enemy(i);
        }
        if let Some(p) = pa {
            self.add_power(i, p as f32);
        }
        let f = &mut self.fighters[i];
        if let Some(v) = vx {
            f.vel.x = v as f32 * f.script_unit();
        }
        if let Some(v) = vy {
            f.vel.y = v as f32 * f.script_unit();
        }
        if let Some(c) = ctrl {
            f.ctrl = c != 0.0;
        }
        if let Some(s) = sp {
            f.spr_priority = s as i32;
        }
        if hdp == 0.0 {
            f.hitdef_active = false;
            f.reversal = None;
            f.hitdef_targets.clear();
        }
        if mhp == 0.0 {
            f.move_contact = 0;
            f.move_hit = 0;
            f.move_guarded = 0;
            f.move_reversed = 0;
            f.move_countered = 0;
        }
        if hcp == 0.0 {
            f.hit_count = 0;
            f.uniq_hit_count = 0;
            f.uniq_hit_keys.clear();
        }
    }
    pub fn face_enemy(&mut self, i: usize) {
        if let Some(e) = self.enemy(i, 0) {
            let ex = self.fighters[e].pos.x;
            let f = &mut self.fighters[i];
            if ex != f.pos.x {
                f.facing = if ex > f.pos.x { 1.0 } else { -1.0 };
            }
        }
    }
    pub fn add_power(&mut self, i: usize, v: f32) {
        let root = self.fighters[i].root;
        if let Some(r) = self.idx_hint(root, i) {
            self.fighters[r].add_power_local(v);
        }
    }

    fn triggered(&self, i: usize, sc: &Controller) -> bool {
        let ctx = Ctx::new(self, i);
        for e in &sc.trigger_all {
            if !truthy(e.eval(&ctx)) {
                return false;
            }
        }
        if sc.triggers.is_empty() {
            return false;
        }
        sc.triggers
            .iter()
            .any(|g| g.iter().all(|e| truthy(e.eval(&ctx))))
    }

    /// Run a state's controllers. Returns true if the state changed.
    pub(crate) fn run_state(
        &mut self,
        i: usize,
        sd_owner: &Arc<CharDef>,
        no: i32,
        in_pause: bool,
    ) -> bool {
        let fallback;
        let sd = if let Some(s) = sd_owner.states.get(&no) {
            s
        } else if no >= 0 {
            fallback = self.common.clone();
            match fallback.states.get(&no) {
                Some(s) => s,
                None => return false,
            }
        } else {
            return false;
        };
        for sc in &sd.controllers {
            if i >= self.fighters.len() || self.fighters[i].destroyed {
                return true;
            }
            if in_pause && !sc.ignore_hitpause {
                continue;
            }
            if !self.triggered(i, sc) {
                self.apply_assigns();
                continue;
            }
            self.apply_assigns();
            if sc.persistent != 1 {
                let f = &mut self.fighters[i];
                if let Some(entry) = f.persist.iter_mut().find(|(k, _)| *k == sc.uid) {
                    if sc.persistent == 0 || f.state_time - entry.1 < sc.persistent {
                        continue;
                    }
                    entry.1 = f.state_time;
                } else {
                    f.persist.push((sc.uid, f.state_time));
                }
            }
            let (sno, sdef, st) = {
                let f = &self.fighters[i];
                (f.state_no, Arc::as_ptr(&f.st_def), f.state_time)
            };
            let id = self.fighters[i].id;
            crate::controllers::run(self, i, sc);
            self.apply_assigns();
            let Some(i2) = self.idx_hint(id, i) else {
                return true;
            };
            if i2 != i {
                return true;
            }
            let f = &self.fighters[i];
            if f.state_no != sno || Arc::as_ptr(&f.st_def) != sdef || (f.state_time == 0 && st != 0)
            {
                return true;
            }
        }
        false
    }

    pub fn has_command(&self, i: usize, name: &str) -> bool {
        let f = &self.fighters[i];
        if name == "holdback" && self.holds_button_guard(i) {
            return true;
        }
        let src = if f.is_helper {
            if f.key_ctrl {
                self.idx(f.root)
            } else {
                None
            }
        } else {
            Some(i)
        };
        let Some(s) = src else { return false };
        if f.asserted_commands
            .iter()
            .any(|(n, t)| *t > 0 && n.eq_ignore_ascii_case(name))
        {
            return true;
        }
        let accepting = if f.is_helper {
            self.round_state == 2
        } else {
            self.round_state == 2 || (self.round_state == 3 && self.won_by_ko)
        };
        if !accepting && !self.training && !self.fighters[s].has_assert(asf::POSTROUNDINPUT) {
            return false;
        }
        if !Arc::ptr_eq(&f.st_def, &f.def) && !Arc::ptr_eq(&f.st_def, &self.common) {
            return f
                .st_def
                .commands
                .iter()
                .find(|c| c.name == name)
                .is_some_and(|c| crate::commands::match_command(&self.fighters[s].history, c));
        }
        self.fighters[s].cmd.active.contains(name)
    }

    fn builtin_transitions(&mut self, i: usize) {
        if !self.fighters[i].ctrl
            || self.fighters[i].ikemen.dizzy
            || self.fighters[i].ikemen.guard_break
            || (self.round_state != 2 && !self.training)
        {
            return;
        }
        let cmd = |m: &Match, n: &str| m.fighters[i].cmd.active.contains(n);
        let s = self.fighters[i].state_no;
        let st = self.fighters[i].state_type;
        if let Some(e) = self.enemy(i, 0) {
            let ex = self.fighters[e].pos.x;
            let auto_turn =
                self.stage.auto_turn && !(self.lanes.active && self.fighters[i].side == 0);
            let f = &mut self.fighters[i];
            if auto_turn
                && !f.has_assert(asf::NOAUTOTURN)
                && matches!(s, 0 | 11 | 20 | 52)
                && st != 'A'
            {
                let should = if ex >= f.pos.x { 1.0 } else { -1.0 };
                if should != f.facing && (ex - f.pos.x).abs() > 1.0 {
                    f.facing = should;
                    if s == 0 && f.def.anims.contains_key(&5) {
                        f.change_anim_own(5, 1);
                    }
                    if s == 11 && f.def.anims.contains_key(&6) {
                        f.change_anim_own(6, 1);
                    }
                }
            }
        }
        if self.fighters[i].has_assert(asf::NOHARDCODEDKEYS) {
            return;
        }
        if st == 'A' {
            let guard_blocked = self.fighters[i].has_assert(asf::NOAIRGUARD);
            let guard_input = self.wants_guard(i, cmd(self, "holdback"));
            if guard_input && !guard_blocked && self.in_guard_threat(i) && !(120..=155).contains(&s)
            {
                let own = self.fighters[i].def.clone();
                self.change_state(i, 120, own);
                return;
            }
        }
        if st == 'S' || st == 'C' {
            let guard_blocked = self.fighters[i].has_assert(if st == 'S' {
                asf::NOSTANDGUARD
            } else {
                asf::NOCROUCHGUARD
            });
            let guard_input = self.wants_guard(i, cmd(self, "holdback"));
            if self.builtin_guard_exit(i, s, guard_input) {
                return;
            }
            if guard_input && !guard_blocked && self.in_guard_threat(i) && !(120..=155).contains(&s)
            {
                let own = self.fighters[i].def.clone();
                self.change_state(i, 120, own);
                return;
            }
            if st == 'S' {
                if cmd(self, "holdup") && !self.fighters[i].has_assert(asf::NOJUMP) {
                    let own = self.fighters[i].def.clone();
                    self.change_state(i, 40, own);
                    return;
                }
                if cmd(self, "holddown")
                    && s != 10
                    && s != 11
                    && !self.fighters[i].has_assert(asf::NOCROUCH)
                {
                    let own = self.fighters[i].def.clone();
                    self.change_state(i, 10, own);
                    return;
                }
                self.builtin_walk(i, s);
            } else if !cmd(self, "holddown")
                && s == 11
                && !self.fighters[i].has_assert(asf::NOSTAND)
            {
                let own = self.fighters[i].def.clone();
                self.change_state(i, 12, own);
            }
        } else if st == 'A' {
            let f = &self.fighters[i];
            let maxj = f.c("movement.airjump.num", 1.0) as i32;
            let h = &f.history;
            let pressed_up = h.at(h.tick) & 1 != 0 && h.at(h.tick - 1) & 1 == 0;
            if s == 50
                && f.air_jumps < maxj
                && !f.outruns_air_jump()
                && !f.has_assert(asf::NOAIRJUMP)
                && pressed_up
                && f.pos.y < -f.c("movement.airjump.height", 35.0) * f.lscl
            {
                self.fighters[i].air_jumps += 1;
                let own = self.fighters[i].def.clone();
                self.change_state(i, 45, own);
            }
            if self.check_air_dash(i) {
                return;
            }
        }
    }

    pub fn in_guard_dist(&self, i: usize) -> bool {
        let me = &self.fighters[i];
        for (enemy, e) in self.fighters.iter().enumerate() {
            if e.faction == me.faction
                || e.destroyed
                || !e.alive
                || e.ikemen.standby
                || e.has_assert(asf::UNGUARDABLE)
                || !self.same_lane(i, enemy)
            {
                continue;
            }
            if e.move_type == 'A' && e.hitdef_active {
                if let Some(h) = &e.hitdef {
                    if !h.guardflag.is_empty()
                        && (e.pos.x - me.pos.x).abs() <= h.guard_dist * e.lscl
                    {
                        return true;
                    }
                }
            }
        }
        self.projectiles.iter().any(|p| {
            p.faction != me.faction
                && !p.dying
                && !p.hitdef.guardflag.is_empty()
                && (p.pos.x - me.pos.x).abs() <= p.guard_dist
        })
    }

    fn physics_step(&mut self, i: usize) {
        if self.power_arena && self.fighters[i].state_no == ENGINE_STATE_ARENA_EXIT {
            power_arena::step_arena_exit(&mut self.fighters[i], self.arena_half);
            return;
        } else if self.fighters[i].pos_freeze {
            self.fighters[i].pos_freeze = false;
            self.update_bind(i);
            return;
        }
        if self.fighters[i].bind.is_some() {
            self.update_bind(i);
            return;
        }
        let mut land = false;
        let gravity = self.mutators.gravity;
        self.fighters[i].soar(gravity);
        let lead = self.dash_lead(i);
        {
            let f = &mut self.fighters[i];
            f.pos.x += f.vel.x * f.facing * f.passive_speed() + lead;
            if self.power_arena {
                f.ground_level = power_arena::platform_floor(
                    arena_layout::of(self.boss.is_some(), self.ordeal.is_some()),
                    f.pos.x,
                    f.pos.y,
                    f.vel.y,
                    self.arena_half,
                );
            }
            f.pos.y += f.vel.y;
            match f.effective_physics() {
                'S' | 'C' => {
                    let sliding = f.move_type == 'H' && f.slide_time > 0;
                    if !sliding {
                        let fr = if f.physics == 'S' {
                            f.c("movement.stand.friction", 0.85)
                        } else {
                            f.c("movement.crouch.friction", 0.82)
                        };
                        f.vel.x *= fr;
                        if f.vel.x.abs() < 0.05 {
                            f.vel.x = 0.0;
                        }
                    }
                    if f.pos.y >= f.ground_level && !(f.vel.y > 0.0 && f.lands_by_script()) {
                        f.pos.y = f.ground_level;
                        if f.state_type != 'A' && f.vel.y > 0.0 {
                            f.vel.y = 0.0;
                        }
                    } else if f.state_type != 'A' && f.move_type != 'A' {
                        f.vel.y =
                            f.vel.y.max(0.0) + f.c("movement.yaccel", 0.44) * f.lscl * gravity;
                    }
                }
                'A' => {
                    f.vel.y += f.c("movement.yaccel", 0.44) * f.lscl * gravity;
                    if f.pos.y >= f.ground_level
                        && f.vel.y > 0.0
                        && !(f.physics == 'N' && f.lands_by_script())
                    {
                        f.pos.y = f.ground_level;
                        f.vel.y = 0.0;
                        f.air_jumps = 0;
                        f.air_dashes = 0;
                        if f.move_type != 'H' || f.state_no == 5201 {
                            land = true;
                        }
                    }
                }
                _ => {}
            }
            if f.slide_time > 0 {
                f.slide_time -= 1;
            }
            if f.move_type == 'H' && f.ghv.xaccel != 0.0 {
                f.vel.x += f.ghv.xaccel;
            }
        }
        if land {
            let recovered = self.fighters[i].state_no == 5201;
            let d = self.fighters[i].def.clone();
            self.change_state(i, 52, d);
            if recovered {
                self.fighters[i].ctrl = true;
            }
        }
    }
    fn rebind(&mut self) {
        for i in 0..self.fighters.len() {
            let Some(b) = self.fighters[i].bind else {
                continue;
            };
            let Some(t) = self.idx(b.to) else { continue };
            let (tx, ty, tf) = (
                self.fighters[t].pos.x,
                self.fighters[t].pos.y,
                self.fighters[t].facing,
            );
            let f = &mut self.fighters[i];
            f.pos.x = tx + b.x * tf;
            f.pos.y = ty + b.y;
            if b.facing != 0 {
                f.facing = if b.facing < 0 { -tf } else { tf };
            }
        }
    }
    pub fn palfx_of(&self, i: usize) -> Option<&PalFx> {
        let f = &self.fighters[i];
        if f.own_pal || !f.is_helper {
            return f.palfx.as_ref();
        }
        f.palfx.as_ref().or_else(|| {
            f.parent
                .and_then(|p| self.idx(p))
                .and_then(|p| self.palfx_of(p))
        })
    }
    pub fn update_bind(&mut self, i: usize) {
        let Some(b) = self.fighters[i].bind else {
            return;
        };
        let Some(t) = self.idx(b.to) else {
            self.fighters[i].bind = None;
            return;
        };
        if b.time == 0 {
            self.fighters[i].bind = None;
            return;
        }
        let (tx, ty, tf) = (
            self.fighters[t].pos.x,
            self.fighters[t].pos.y,
            self.fighters[t].facing,
        );
        let f = &mut self.fighters[i];
        f.pos.x = tx + b.x * tf;
        f.pos.y = ty + b.y;
        if b.facing != 0 {
            f.facing = if b.facing < 0 { -tf } else { tf };
        }
        if b.time > 0 {
            f.bind.as_mut().unwrap().time -= 1;
        }
    }

    // ---------------------------------------------------------------- round flow
    /// Zoom limits from the team sizes (call before `start_round`): 1v1 = no zoom-out, 5v5 = up to 1.8× the field.
    pub fn set_zoom_for_teams(&mut self, per_side: usize, ground_k: f32) {
        let n = per_side.max(1) as f32 - 1.0;
        let stage_out = if self.stage.zoom_out > 0.0 {
            1.0 / self.stage.zoom_out
        } else {
            1.0
        };
        self.zoom_min = 1.0 + 0.1 * n;
        self.zoom_max = (1.0 + 0.2 * n).max(stage_out);
        self.zoom = self.zoom_min;
        self.zoffset0 = self.stage.zoffset;
        self.ground_k = ground_k;
        self.apply_zoom();
    }
    pub(crate) fn refresh_stage_camera(&mut self) {
        self.apply_zoom();
        self.camera.x =
            crate::clamp::ordered(self.camera.x, self.stage.bound_left, self.stage.bound_right);
        self.camera.y =
            crate::clamp::ordered(self.camera.y, self.stage.bound_high, self.stage.bound_low);
    }
    pub(crate) fn apply_zoom(&mut self) {
        self.view_w = BASE_W * self.zoom;
        self.view_h = BASE_H * self.zoom;
        if self.zoffset0 != 0.0 {
            self.stage.zoffset = self.zoffset0 + (self.view_h - BASE_H) * self.ground_k;
        }
    }
    pub fn start_round(&mut self) {
        self.round_state = 0;
        self.round_time = 0;
        self.intro_skipped = false;
        self.timer = if self.round_ticks > 0 {
            self.round_ticks
        } else {
            99 * 60
        };
        self.winner_side = -1;
        self.slow_mo = 0;
        self.won_by_ko = false;
        self.first_attack = None;
        for f in self.fighters.iter_mut() {
            f.received_damage = 0.0;
            f.received_hits = 0;
            f.combo_count = 0;
            f.combo_damage = 0.0;
            f.combo_target = None;
            f.combo_timer = 0;
        }
        self.explods.clear();
        self.projectiles.clear();
        self.pause = None;
        self.beam_clash = None;
        self.fighters.retain(|f| !f.is_helper || f.preserve);
        self.reset_round_camera();
        self.reset_ring3d();
        if let Some(bg) = self.bg.as_mut() {
            bg.reset();
        }
        let mut slot = [0usize; 2];
        let team_n = [
            self.fighters
                .iter()
                .filter(|f| !f.is_helper && f.side == 0)
                .count(),
            self.fighters
                .iter()
                .filter(|f| !f.is_helper && f.side != 0)
                .count(),
        ];
        let spawns = self.random_spawns(team_n);
        let first = self.round_no == 1;
        for i in 0..self.fighters.len() {
            if self.fighters[i].is_helper {
                continue;
            }
            let (p1x, p2x) = (self.stage.p1x, self.stage.p2x);
            let side = self.fighters[i].side;
            let rn = slot[0] + slot[1];
            let k = {
                let s = side.min(1);
                slot[s] += 1;
                (slot[s] - 1) as f32
            };
            let gap = if team_n[side.min(1)] <= 2 {
                52.0
            } else {
                130.0 / (team_n[side.min(1)] - 1) as f32
            };
            let mut pos = V2 {
                x: if side == 0 {
                    p1x - gap * k
                } else {
                    p2x + gap * k
                },
                y: 0.0,
            };
            let mut facing = if side == 0 { 1.0 } else { -1.0 };
            if let Some(&(x, face)) = spawns.as_ref().map(|v| &v[rn]) {
                pos.x = x;
                facing = face;
            }
            self.reset_fighter_for_round(i, pos, facing, first);
        }
        if self.training {
            for f in self.fighters.iter_mut().filter(|f| !f.is_helper) {
                f.power = f.power_max;
            }
        }
        if self.team_tag {
            self.reset_tag_round();
        }
        if self.opening_form > 0 {
            self.awaken_boss_phase(self.opening_form);
        }
        self.wake_final_boss_fury();
        self.calm_ordeal();
        self.frame_round_opening();
        let decider = self.rounds_to_win > 1
            && self.wins[0] == self.rounds_to_win - 1
            && self.wins[1] == self.rounds_to_win - 1;
        self.announce = Some(Announce {
            text: if decider {
                "FINAL ROUND".into()
            } else {
                format!("ROUND {}", self.round_no)
            },
            time: 70,
            total: 70,
            kind: AnnounceKind::Round,
        });
        self.events.push(Event::RoundStart(self.round_no));
    }

    fn round_logic(&mut self) {
        match self.round_state {
            0 if self.round_time > 40 => {
                self.round_state = 1;
                self.round_time = 0;
                if self.intro_ticks > 0 && self.round_no == 1 {
                    // face-off: the first fighter of each side poses, the rest of the team stands ready
                    let mut seen = [false; 2];
                    for i in self.root_indices() {
                        let s = self.fighters[i].side.min(1);
                        if seen[s]
                            || !self.fighters[i].def.anims.contains_key(&190)
                            || (190..=199).contains(&self.fighters[i].state_no)
                        {
                            continue;
                        }
                        seen[s] = true;
                        let taunt = s == 1 && self.fighters[i].def.anims.contains_key(&195);
                        self.enter_face_off(i, taunt);
                    }
                }
            }
            // MUGEN: "FIGHT!" waits while any player asserts the Intro flag (capped for safety)
            1 if self.round_time
                > 60 + if self.round_no == 1 {
                    self.intro_ticks
                } else {
                    0
                }
                && (self.global_asserts & gsf::INTRO == 0
                    || self.intro_skipped
                    || self.round_time > 600) =>
            {
                self.round_state = 2;
                self.round_time = 0;
                self.announce = Some(Announce {
                    text: "FIGHT!".into(),
                    time: 50,
                    total: 50,
                    kind: AnnounceKind::Fight,
                });
                self.events.push(Event::Fight);
                for f in self.fighters.iter_mut() {
                    if !f.is_helper
                        && (f.state_no == 0
                            || f.state_no == 5900
                            || f.state_no == ENGINE_STATE_FACE_OFF
                            || f.state_no == ENGINE_STATE_FACE_OFF_TAUNT)
                    {
                        f.ctrl = true;
                    }
                }
                self.leave_intro_states();
                self.announce_fury();
            }
            2 => {
                self.climb_final_boss();
                self.keep_an_oath();
                if self.round_time >= 50
                    && self.pause.is_none()
                    && self.wins.iter().any(|&wins| wins > 0)
                {
                    self.awaken_defeated_boss();
                }
                if !self.training
                    && self.round_ticks > 0
                    && self.pause.is_none()
                    && self.global_asserts & (gsf::TIMERFREEZE | gsf::ROUNDFREEZE) == 0
                {
                    self.timer = (self.timer - 1).max(0);
                }
                let (root_buf, root_len) = self.root_index_buf();
                let roots = &root_buf[..root_len];
                if self.training {
                    for &i in roots {
                        if !self.fighters[i].alive || self.fighters[i].state_no == 5150 {
                            self.fighters[i].alive = true;
                            self.fighters[i].life = self.fighters[i].life_max;
                            self.fighters[i].move_type = 'I';
                            self.fighters[i].ctrl = true;
                            let d = self.fighters[i].def.clone();
                            self.change_state(i, 0, d);
                        }
                        if self.fighters[i].life <= 0.0 {
                            self.fighters[i].life = 1.0;
                        }
                        if self.fighters[i].move_type != 'H'
                            && self.fighters[i].state_time > 90
                            && self.fighters[i].life < self.fighters[i].life_max
                        {
                            self.fighters[i].life = self.fighters[i].life_max;
                        }
                    }
                    return;
                }
                let ko_disabled = self.global_asserts & gsf::GLOBALNOKO != 0 || self.ring_out;
                let mut dead: Vec<usize> = roots
                    .iter()
                    .copied()
                    .filter(|&i| {
                        self.arena_exit_complete(i)
                            || (self.fighters[i].life <= 0.0
                                && !ko_disabled
                                && !self.fighters[i].has_assert(asf::NOKO))
                    })
                    .collect();
                let team_life = |m: &Match, s: usize| -> (f32, f32) {
                    roots
                        .iter()
                        .filter(|&&i| m.fighters[i].side == s)
                        .fold((0.0, 0.0), |a, &i| {
                            (
                                a.0 + m.fighters[i].life.max(0.0),
                                a.1 + m.fighters[i].life_max,
                            )
                        })
                };
                if self.team_simul || self.team_tag {
                    // a fallen teammate stays down; the round ends only when a whole team is KO'd
                    for &i in &dead {
                        self.fighters[i].alive = false;
                    }
                    let out = |m: &Match, s: usize| {
                        !(s == 1 && m.swarm_pending())
                            && roots
                                .iter()
                                .filter(|&&i| m.fighters[i].side == s)
                                .all(|&i| {
                                    m.fighters[i].life <= 0.0
                                        && !m.fighters[i].has_assert(asf::NOKO)
                                })
                    };
                    let (o0, o1) = (out(self, 0), out(self, 1));
                    dead = roots
                        .iter()
                        .copied()
                        .filter(|&i| {
                            (self.fighters[i].side == 0 && o0) || (self.fighters[i].side == 1 && o1)
                        })
                        .collect();
                }
                if !dead.is_empty() || (self.timer <= 0 && !self.arena_exit_pending()) {
                    self.round_state = 3;
                    self.round_time = 0;
                    self.won_by_ko = !dead.is_empty();
                    if !dead.is_empty() {
                        for &i in &dead {
                            self.fighters[i].alive = false;
                        }
                        let sides_dead = [
                            dead.iter().any(|&i| self.fighters[i].side == 0),
                            dead.iter().any(|&i| self.fighters[i].side == 1),
                        ];
                        self.winner_side = if sides_dead[0] && sides_dead[1] {
                            -2
                        } else if sides_dead[0] {
                            1
                        } else {
                            0
                        };
                        let slow = self.global_asserts & gsf::NOKOSLOW == 0;
                        self.slow_mo = if slow { 75 } else { 0 };
                        self.announce = Some(Announce {
                            text: if sides_dead[0] && sides_dead[1] {
                                "DOUBLE K.O.".into()
                            } else if dead.iter().any(|&i| self.arena_exit_complete(i)) {
                                "RING OUT".into()
                            } else {
                                "K.O.".into()
                            },
                            time: 110,
                            total: 110,
                            kind: AnnounceKind::Ko,
                        });
                        self.events.push(Event::Ko {
                            loser_side: self.fighters[dead[0]].side,
                            silent: self.global_asserts & gsf::NOKOSND != 0,
                            slow,
                        });
                        if !dead.iter().any(|&i| self.arena_exit_complete(i)) {
                            self.finish_arm();
                        }
                    } else {
                        let (l0, l1) = (team_life(self, 0), team_life(self, 1));
                        let (r0, r1) = (l0.0 / l0.1.max(1.0), l1.0 / l1.1.max(1.0));
                        self.winner_side = if (r0 - r1).abs() < 1e-6 {
                            -2
                        } else if r0 > r1 {
                            0
                        } else {
                            1
                        };
                        self.announce = Some(Announce {
                            text: "TIME OVER".into(),
                            time: 110,
                            total: 110,
                            kind: AnnounceKind::Other,
                        });
                    }
                }
            }
            3 => {
                let settled = self.roots().all(|f| {
                    f.ikemen.standby
                        || if f.alive {
                            f.move_type != 'H' && (f.ctrl || f.state_no == 0)
                        } else {
                            f.state_no == 5150
                                || f.state_no == 5110
                                || (self.power_arena && f.state_no == ENGINE_STATE_ARENA_EXIT)
                        }
                });
                if ((settled && self.round_time > 90) || self.round_time > 300)
                    && (self.global_asserts & crate::flags::gsf::ROUNDNOTOVER == 0
                        || self.round_time > 900)
                    && !self.finish_holding()
                {
                    self.round_state = 4;
                    self.round_time = 0;
                    let decides = self.winner_side >= 0
                        && self.wins[self.winner_side as usize] + 1 >= self.rounds_to_win;
                    for (k, i) in self.root_indices().into_iter().enumerate() {
                        if !self.fighters[i].alive {
                            // every KO plays its own defeat sequence: a different one each round, the longest on the match-deciding one
                            let v = if decides {
                                3
                            } else {
                                (self.round_no as usize - 1 + k) % 3
                            };
                            if !self.arena_exit_complete(i)
                                && self.fighters[i].def.anims.contains_key(&(197 + v as i32))
                            {
                                let d = self.fighters[i].def.clone();
                                self.change_state(i, 5190 + v as i32, d);
                            }
                            continue;
                        }
                        self.fighters[i].ctrl = false;
                        let d = self.fighters[i].def.clone();
                        let s = self.fighters[i].side as i32;
                        let no = if self.winner_side == s {
                            180
                        } else if self.winner_side == -2 {
                            175
                        } else {
                            170
                        };
                        self.change_state(i, no, d);
                    }
                    self.award_round();
                    let text = if self.winner_side >= 0 {
                        self.winner_text(self.winner_side as usize)
                    } else {
                        "DRAW".into()
                    };
                    self.announce = Some(Announce {
                        text,
                        time: 150,
                        total: 150,
                        kind: AnnounceKind::Win,
                    });
                    self.events.push(Event::RoundEnd(self.winner_side));
                }
            }
            4 if self.round_time
                > if self.wins[0] >= self.rounds_to_win || self.wins[1] >= self.rounds_to_win {
                    250
                } else {
                    170
                } =>
            {
                if self.wins[0] >= self.rounds_to_win || self.wins[1] >= self.rounds_to_win {
                    if !self.match_over {
                        self.match_over = true;
                        self.events
                            .push(Event::MatchOver(if self.wins[0] > self.wins[1] {
                                0
                            } else {
                                1
                            }));
                    }
                } else {
                    self.round_no += 1;
                    self.start_round();
                }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- tick
    /// Advance one 1/60s tick. `inputs[k]` = bits for the k-th root player.
    pub fn tick(&mut self, inputs: &[u32]) {
        if self.slow_mo > 0 {
            self.slow_mo -= 1;
            if self.slow_mo % 3 != 0 {
                self.visual_timers();
                return;
            }
        }
        if std::mem::take(&mut self.restart_pending) {
            self.wins = [0, 0];
            self.session.reset_streaks();
            self.round_no = 1;
            self.start_round();
        }
        self.game_time += 1;
        if self.global_asserts & gsf::ROUNDFREEZE == 0 {
            self.round_time += 1;
        }
        self.skip_intro_on_request(inputs);
        self.round_logic();
        self.settle_intro_leftovers();
        self.global_asserts = 0;
        for p in [&mut self.all_palfx, &mut self.bg_palfx] {
            if p.as_ref().is_some_and(|fx| fx.expired()) {
                *p = None;
            }
        }
        let paused_by = self.pause.as_ref().map(|p| (p.by, p.move_time, p.is_super));
        let victory_screen = self.round_state >= 4;
        if victory_screen {
            for f in self.fighters.iter_mut().filter(|f| f.is_helper) {
                f.asserts |= crate::fighter::asf::INVISIBLE;
            }
        }
        let frozen_by_pause = |f: &Fighter| {
            (victory_screen && f.is_helper)
                || match paused_by {
                    None => false,
                    Some((by, mt, sup)) => {
                        !(f.id == by && mt > 0)
                            && !f.pause_bool
                            && (if sup {
                                f.super_move_time
                            } else {
                                f.pause_move_time
                            }) <= 0
                    }
                }
        };
        let mut k = 0;
        let mut awaken = [0usize; 8];
        let mut awaken_len = 0;
        let mut tag_requests = [0usize; 8];
        let mut tag_len = 0;
        let tagged = self.team_tag;
        for (fi, f) in self.fighters.iter_mut().enumerate() {
            if f.is_helper {
                continue;
            }
            let mut bits = if (self.power_arena && f.state_no == ENGINE_STATE_ARENA_EXIT)
                || f.has_assert(asf::NOINPUT)
            {
                0
            } else {
                inputs.get(k).copied().unwrap_or(0) & !crate::input::k::PILOT
            };
            if tagged {
                if bits & crate::input::k::TAG != 0 && tag_len < tag_requests.len() {
                    tag_requests[tag_len] = fi;
                    tag_len += 1;
                }
                bits &= !crate::input::k::TAG;
                if f.ikemen.standby {
                    bits = 0;
                }
            }
            if inputs
                .get(k)
                .is_some_and(|b| b & crate::input::k::PILOT != 0)
            {
                bits = f.sense_form_wheel(bits, self.round_state == 2 && paused_by.is_none());
            }
            if (bits & crate::input::k::T != 0 || f.wheel.wish.is_some())
                && awaken_len < awaken.len()
            {
                awaken[awaken_len] = fi;
                awaken_len += 1;
            }
            f.piloted = inputs
                .get(k)
                .is_some_and(|b| b & crate::input::k::PILOT != 0);
            k += 1;
            bits = f.sense_taunt(bits);
            bits = f.rush.sense(bits);
            if self.lanes.active {
                f.lane_step(&mut bits, &self.lanes, &self.stage);
            }
            let steers = self.ring3d.is_some() || self.lanes.active;
            let ring_buttons = if steers {
                bits & crate::input::k::RING_MASK
            } else {
                0
            };
            if steers {
                f.footwork.read(bits, f.facing);
            }
            f.guard_button = (self.lanes.active || self.swarm.is_some() || self.ring3d.is_some())
                && bits & crate::input::k::GUARD != 0;
            bits &= !(crate::input::k::BRAWLER_MASK | crate::input::k::RING_MASK);
            if f.assert_input.1 > 0 {
                bits |= f.assert_input.0;
                f.assert_input.1 -= 1;
            }
            if f.input_shift > 0 {
                let (b, fa) = (bits, f.facing as i32);
                for _ in 0..f.input_shift {
                    f.history.push(b, fa);
                }
            } else if f.input_shift < 0 {
                f.history.rewind(f.input_shift);
            }
            f.input_shift = 0;
            f.history.push(bits, f.facing as i32);
            let paused = f.hit_pause > 0 || f.hit_shake > 0 || frozen_by_pause(f);
            f.cmd.update(&f.history, &f.def.commands, paused);
            f.asserted_commands.retain_mut(|(_, t)| {
                *t -= 1;
                *t > 0
            });
            f.read_ring_buttons(ring_buttons);
            f.angle_draw = false;
            f.draw_scale = [1.0, 1.0];
        }
        for &fi in &awaken[..awaken_len] {
            if self.fighters[fi].wheel.wish.is_some() {
                self.grant_wheel_wish(fi);
            } else if !self.try_transform(fi) {
                self.try_potential(fi);
            }
        }
        self.rush_step();
        self.taunt_step();
        self.side_pick_step();
        if tagged {
            self.tag_step(&tag_requests[..tag_len]);
        }
        let mut ids = std::mem::take(&mut self.tick_ids);
        ids.clear();
        self.collect_run_order(&mut ids);
        for (order_i, &id) in ids.iter().enumerate() {
            let Some(i) = self.idx_hint(id, order_i) else {
                continue;
            };
            if frozen_by_pause(&self.fighters[i]) {
                self.run_minus4_paused(i);
                continue;
            }
            let f = &mut self.fighters[i];
            let frozen = f.hit_pause > 0 || f.hit_shake > 0;
            f.width_override = None;
            f.height_override = None;
            f.clsn_mods.retain_mut(|c| {
                if c.time > 0 {
                    c.time -= 1;
                }
                c.time != 0
            });
            f.player_push = !f.ikemen.standby;
            f.trans = None;
            f.draw_offset = V2::default();
            if !frozen {
                (f.screen_bound, f.move_camera) = (true, [true; 2]);
                f.age_hit_filters();
            }
            if f.palfx.as_ref().is_some_and(|p| p.expired()) {
                f.palfx = None;
            }
            if (!frozen || f.has_assert(asf::ANIMATEHITPAUSE)) && !f.has_assert(asf::ANIMFREEZE) {
                f.advance_anim();
            }
            self.run_states(i);
            if let Some(i) = self.idx_hint(id, order_i) {
                self.fighters[i].state_pending = false;
            }
        }
        if paused_by.is_some() {
            if let Some(p) = self.pause.as_mut() {
                if p.move_time > 0 {
                    p.move_time -= 1;
                }
            }
        }
        if let Some((_, _, sup)) = paused_by {
            for f in self.fighters.iter_mut() {
                let t = if sup {
                    &mut f.super_move_time
                } else {
                    &mut f.pause_move_time
                };
                if *t > 0 {
                    *t -= 1;
                }
            }
        }
        crate::ikemen::tick(self);
        for (order_i, &id) in ids.iter().enumerate() {
            let Some(i) = self.idx_hint(id, order_i) else {
                continue;
            };
            if frozen_by_pause(&self.fighters[i]) {
                continue;
            }
            {
                let f = &mut self.fighters[i];
                if f.hit_pause > 0 || f.hit_shake > 0 {
                    if f.hit_pause > 0 {
                        f.hit_pause -= 1;
                    }
                    if f.hit_shake > 0 {
                        f.hit_shake -= 1;
                    }
                    continue;
                }
            }
            self.physics_step(i);
            let f = &mut self.fighters[i];
            if !f.state_pending {
                f.state_time += 1;
            }
            f.ghv.spend_overridden_damage();
            if f.form > 0 {
                f.form_time += 1;
                f.power = (f.power + 1.2).min(f.power_max);
            }
            f.tick_passive(self.round_state == 2);
            f.tick_potential();
            if self.round_state == 2 {
                f.tick_awakening_gift();
            }
            // the final boss keeps charging on its own (a super every ~10 s even when not hitting)
            if f.def.boss && self.round_state == 2 && f.alive {
                f.power = (f.power
                    + if f.form >= 3 {
                        1.2
                    } else if f.form >= 2 {
                        0.85
                    } else {
                        0.35
                    })
                .min(f.power_max);
                if f.form >= 3 && f.move_type != 'H' && f.life < f.life_max {
                    f.life = (f.life + 0.22).min(f.life_max);
                } else if f.form >= 2 && f.move_type != 'H' && f.life < f.life_max {
                    f.life = (f.life + 0.12).min(f.life_max);
                }
            }
            if f.move_type == 'H' {
                if f.hit_over_time > 0 {
                    f.hit_over_time -= 1;
                }
                f.fall_time += 1;
            } else {
                f.juggle_ledger.clear();
                f.super_defence_mul = 1.0;
            }
            if f.move_contact > 0 {
                f.move_contact += 1;
            }
            if f.move_hit > 0 {
                f.move_hit += 1;
            }
            if f.move_guarded > 0 {
                f.move_guarded += 1;
            }
            if f.move_countered > 0 {
                f.move_countered += 1;
            }
            if let Some(p) = f.palfx.as_mut() {
                p.elapsed += 1;
            }
            let tp = f
                .after_image
                .as_ref()
                .and_then(|_| f.frame())
                .map(|fr| TrailPoint {
                    x: f.pos.x,
                    y: f.pos.y,
                    group: fr.group,
                    index: fr.index,
                    fx: fr.x,
                    fy: fr.y,
                    flip_h: fr.flip_h,
                    facing: f.facing,
                });
            if let Some(ai) = f.after_image.as_mut() {
                ai.ticks += 1;
                if let Some(tp) = tp.filter(|_| (ai.ticks - 1) % ai.params.time_gap.max(1) == 0) {
                    ai.trail.insert(0, tp);
                }
                ai.trail.truncate(ai.length);
                if ai.time > 0 {
                    ai.time -= 1;
                    if ai.time == 0 {
                        f.after_image = None;
                    }
                }
            }
        }
        self.tick_ids = ids;
        self.rescue_stuck();
        self.ring_step();
        self.push_and_bound();
        self.rebind();
        self.free_captives();
        self.dismiss_lost_helpers();
        self.boss_step();
        self.grudge_step();
        self.detect_hits();
        self.lane_bowling_step();
        self.ordeal_step();
        self.ring_out_step();
        self.stage_objects_step();
        self.power_arena_ring_outs();
        self.swarm_step();
        self.elixir_step();
        self.bound_fighters();
        crate::ikemen::life::maintain(self);
        let paused = paused_by.is_some();
        self.beam_clash_step(inputs, paused);
        self.update_projectiles(paused);
        for f in self.fighters.iter_mut() {
            for o in f.hit_overrides.iter_mut() {
                if let Some(h) = o {
                    if h.time > 0 {
                        h.time -= 1;
                        if h.time == 0 {
                            *o = None;
                        }
                    }
                }
            }
        }
        self.update_explods(paused);
        self.settle_lanes();
        if !self.lane_scroll_step() && self.global_asserts & gsf::CAMERAFREEZE == 0 {
            self.update_camera();
        }
        if !paused || self.pause.as_ref().is_some_and(|p| !p.pause_bg) {
            self.bg_time += 1;
            if let Some(bg) = self.bg.as_mut() {
                bg.step();
            }
        }
        self.visual_timers();
        self.skip_asserted_announcements();
        if let Some(p) = self.pause.as_mut() {
            p.time -= 1;
            if p.time <= 0 {
                self.pause = None;
            }
        }
        for f in self.fighters.iter_mut() {
            if f.hit_pause == 0 && f.hit_shake == 0 && f.unhittable > 0 {
                f.unhittable -= 1;
            }
            if f.combo_timer > 0 {
                f.combo_timer -= 1;
                if f.combo_timer == 0 {
                    f.combo_count = 0;
                    f.combo_damage = 0.0;
                    f.combo_target = None;
                }
            }
            f.sprite_remap.retain_mut(|(_, _, t)| {
                if *t > 0 {
                    *t -= 1;
                }
                *t != 0
            });
            let mut clear_transform = false;
            if let Some((_, _, _, t)) = f.sprite_transform.as_mut() {
                if *t > 0 {
                    *t -= 1;
                    clear_transform = *t == 0;
                }
            }
            if clear_transform {
                f.sprite_transform = None;
            }
        }
        // drop stale targets
        for k in 0..self.fighters.len() {
            if self.fighters[k].targets.is_empty() {
                continue;
            }
            let (st, mc) = (self.fighters[k].state_time, self.fighters[k].move_contact);
            let mut targets = std::mem::take(&mut self.fighters[k].targets);
            targets.retain(|(t, _)| {
                self.fighters
                    .iter()
                    .any(|f| f.id == *t && !f.destroyed && (f.move_type == 'H' || st < 2 || mc > 0))
            });
            self.fighters[k].targets = targets;
        }
    }

    fn collect_run_order(&self, ids: &mut Vec<u32>) {
        if self
            .fighters
            .iter()
            .all(|f| f.asserts & (asf::RUNFIRST | asf::RUNLAST) == 0)
        {
            ids.extend(self.fighters.iter().map(|f| f.id));
            return;
        }
        ids.reserve(self.fighters.len());
        let rank = |f: &Fighter| {
            if f.has_assert(asf::RUNFIRST) && !f.has_assert(asf::RUNLAST) {
                0u8
            } else if f.has_assert(asf::RUNLAST) && !f.has_assert(asf::RUNFIRST) {
                2
            } else {
                1
            }
        };
        for r in 0..3u8 {
            ids.extend(self.fighters.iter().filter(|f| rank(f) == r).map(|f| f.id));
        }
    }

    pub fn run_order_ids(&self) -> Vec<u32> {
        let mut ids = vec![];
        self.collect_run_order(&mut ids);
        ids
    }

    fn skip_asserted_announcements(&mut self) {
        let Some(kind) = self.announce.as_ref().map(|a| a.kind) else {
            return;
        };
        let skipped = match kind {
            AnnounceKind::Round => gsf::SKIPROUNDDISPLAY,
            AnnounceKind::Fight => gsf::SKIPFIGHTDISPLAY,
            AnnounceKind::Ko => gsf::SKIPKODISPLAY,
            AnnounceKind::Win => gsf::SKIPWINDISPLAY,
            AnnounceKind::Other => 0,
        };
        if self.global_asserts & skipped != 0 {
            self.announce = None;
        }
    }

    pub fn fighter_pal(&self, i: usize) -> crate::palette::PalParams {
        let own = possession::shade(
            self.palfx_of(i).map(|p| p.params()).unwrap_or_default(),
            self.fighters[i].possessed,
        );
        match &self.all_palfx {
            Some(a) => own.combine(a.params()),
            None => own,
        }
    }
    pub fn stage_pal(&self) -> crate::palette::PalParams {
        let bg = self
            .bg_palfx
            .as_ref()
            .map(|p| p.params())
            .unwrap_or_default();
        match &self.all_palfx {
            Some(a) => bg.combine(a.params()),
            None => bg,
        }
    }
    fn visual_timers(&mut self) {
        for p in [&mut self.all_palfx, &mut self.bg_palfx] {
            if let Some(fx) = p.as_mut() {
                fx.elapsed += 1;
            }
        }
        if self.shake_time > 0 {
            self.shake_time -= 1;
            self.shake_elapsed += 1;
        }
        if let Some((t, _)) = self.flash.as_mut() {
            *t -= 1;
            if *t <= 0 {
                self.flash = None;
            }
        }
        if let Some(a) = self.announce.as_mut() {
            a.time -= 1;
            if a.time <= 0 {
                self.announce = None;
            }
        }
    }

    /// Safety net for scripts that never hand control back: a fighter lying down past `data.liedown.time` (the M.U.G.E.N. engine
    /// stands it up itself, many characters' own common1.cns has no exit from 5110) or without control for 15 s goes back to a
    /// controllable state instead of freezing the character for the rest of the match.
    fn rescue_stuck(&mut self) {
        const NO_CTRL_LIMIT: i32 = 400;
        for i in 0..self.fighters.len() {
            let free = {
                let f = &self.fighters[i];
                f.alive && !f.is_helper && f.round_free(self.round_state == 2, self.pause.is_some())
            };
            let f = &mut self.fighters[i];
            f.no_ctrl_ticks = if free && !f.ctrl && f.counts_as_stuck() {
                f.no_ctrl_ticks + 1
            } else {
                0
            };
            let lying = free
                && f.state_no == 5110
                && f.state_time >= f.def.c("data.liedown.time", 60.0) as i32
                && (f.asserts & asf::NOGETUPFROMLIEDOWN == 0);
            if !lying && f.no_ctrl_ticks <= NO_CTRL_LIMIT && !f.hit_state_overstay(free) {
                continue;
            }
            f.no_ctrl_ticks = 0;
            if !lying {
                f.ikemen.rescued += 1;
                eprintln!(
                    "watchdog: {} stuck in state {} (ctrl {}), forcing recovery",
                    f.def.name, f.state_no, f.ctrl
                );
            }
            let def = f.def.clone();
            let getup =
                lying && (def.states.contains_key(&5120) || self.common.states.contains_key(&5120));
            let airborne = !getup
                && f.pos.y < f.ground_level - 1.0
                && (def.states.contains_key(&50) || self.common.states.contains_key(&50));
            if !getup {
                let f = &mut self.fighters[i];
                f.vel = V2::default();
                f.ctrl = true;
                if !airborne && f.pos.y < f.ground_level {
                    f.pos.y = f.ground_level;
                }
            }
            self.change_state(
                i,
                if getup {
                    5120
                } else if airborne {
                    50
                } else {
                    0
                },
                def,
            );
            if !getup {
                let f = &mut self.fighters[i];
                f.ctrl = true;
                if airborne {
                    f.state_type = 'A';
                    f.physics = 'A';
                }
            }
        }
    }

    fn push_and_bound(&mut self) {
        let n = self.fighters.len();
        let mut cache = [(0.0f32, 0.0f32, 0.0f32, 0.0f32, false); 128];
        if n <= cache.len() {
            for (slot, f) in cache[..n].iter_mut().zip(self.fighters.iter()) {
                let ok = !f.destroyed
                    && (!f.is_helper || f.helper_player)
                    && f.player_push
                    && f.state_type != 'L';
                if ok {
                    let lw = if f.facing > 0.0 {
                        f.front_width()
                    } else {
                        f.back_width()
                    };
                    let rw = if f.facing > 0.0 {
                        f.back_width()
                    } else {
                        f.front_width()
                    };
                    *slot = (
                        f.pos.y - f.height_top(),
                        f.pos.y + f.height_bottom(),
                        lw,
                        rw,
                        true,
                    );
                }
            }
        }
        for a in 0..n {
            if n <= cache.len() && !cache[a].4 {
                continue;
            }
            for b in a + 1..n {
                if n <= cache.len() && !cache[b].4 {
                    continue;
                }
                let (fa, fb) = (&self.fighters[a], &self.fighters[b]);
                if fa.faction == fb.faction || !self.same_lane(a, b) {
                    continue;
                }
                let (a_top, a_bot, a_lw, a_rw, b_top, b_bot, b_lw, b_rw) = if n <= cache.len() {
                    let ca = cache[a];
                    let cb = cache[b];
                    (ca.0, ca.1, ca.2, ca.3, cb.0, cb.1, cb.2, cb.3)
                } else {
                    let pushable = |f: &Fighter| {
                        !f.destroyed
                            && (!f.is_helper || f.helper_player)
                            && f.player_push
                            && f.state_type != 'L'
                    };
                    if !pushable(fa) || !pushable(fb) {
                        continue;
                    }
                    let al = if fa.facing > 0.0 {
                        fa.front_width()
                    } else {
                        fa.back_width()
                    };
                    let ar = if fa.facing > 0.0 {
                        fa.back_width()
                    } else {
                        fa.front_width()
                    };
                    let bl = if fb.facing > 0.0 {
                        fb.front_width()
                    } else {
                        fb.back_width()
                    };
                    let br = if fb.facing > 0.0 {
                        fb.back_width()
                    } else {
                        fb.front_width()
                    };
                    (
                        fa.pos.y - fa.height_top(),
                        fa.pos.y + fa.height_bottom(),
                        al,
                        ar,
                        fb.pos.y - fb.height_top(),
                        fb.pos.y + fb.height_bottom(),
                        bl,
                        br,
                    )
                };
                if a_top > b_bot || b_top > a_bot {
                    continue;
                }
                let (l, r, lw, rw) = if fa.pos.x <= fb.pos.x {
                    (a, b, a_lw, b_rw)
                } else {
                    (b, a, b_lw, a_rw)
                };
                let (fl, fr) = (&self.fighters[l], &self.fighters[r]);
                let overlap = fl.pos.x + lw - (fr.pos.x - rw);
                if overlap > 0.0 {
                    let (mut lp, mut rp) = (overlap / 2.0, overlap / 2.0);
                    if self.classic_pushbox {
                        if fl.state_type == 'A' && fr.state_type != 'A' {
                            lp = overlap;
                            rp = 0.0;
                        } else if fr.state_type == 'A' && fl.state_type != 'A' {
                            rp = overlap;
                            lp = 0.0;
                        }
                    }
                    match (fl.has_assert(asf::IMMOVABLE), fr.has_assert(asf::IMMOVABLE)) {
                        (true, false) => {
                            lp = 0.0;
                            rp = overlap;
                        }
                        (false, true) => {
                            lp = overlap;
                            rp = 0.0;
                        }
                        (true, true) => {
                            lp = 0.0;
                            rp = 0.0;
                        }
                        (false, false) => {}
                    }
                    self.fighters[l].pos.x -= lp;
                    self.fighters[r].pos.x += rp;
                }
            }
        }
        self.bound_fighters();
    }
    pub fn update_camera(&mut self) {
        let (mut minx, mut maxx, mut highest, mut any, mut any_y) =
            (f32::MAX, f32::MIN, f32::MAX, false, false);
        let (mut lo, mut hi, mut live) = (f32::MAX, f32::MIN, false);
        for f in self.roots() {
            if f.destroyed {
                continue;
            }
            if !f.ikemen.standby {
                if f.move_camera[0] {
                    minx = minx.min(f.pos.x);
                    maxx = maxx.max(f.pos.x);
                    any = true;
                }
                if f.move_camera[1] {
                    highest = highest.min(f.pos.y);
                    any_y = true;
                }
            }
            if f.alive && f.move_camera[0] {
                lo = lo.min(f.pos.x);
                hi = hi.max(f.pos.x);
                live = true;
            }
        }
        if !any {
            return;
        }
        if self.power_arena {
            self.track_power_arena(minx, maxx);
            return;
        }
        if self.ring3d.is_some() {
            self.track_ring();
            return;
        }
        if !any_y {
            highest = 0.0;
        }
        let natural = if self.zoom_max > 1.0 {
            let need = if !live {
                self.zoom_min
            } else {
                (hi - lo + 150.0) / BASE_W
            };
            crate::clamp::ordered(need, self.zoom_min, self.zoom_max)
        } else {
            self.zoom_min
        };
        let fit = self.fit_camera_target();
        if let Some(fit) = &fit {
            self.consume_zoom_tick();
            self.step_fit_camera(fit);
        }
        let (offset, bound) = if fit.is_some() {
            (V2::default(), true)
        } else {
            self.step_zoom(natural)
        };
        let half = self.view_w / 2.0;
        let t = self.stage.tension.clamp(0.0, half);
        let (lo, hi) = (
            (maxx - half + t).max(self.stage.bound_left),
            (minx + half - t).min(self.stage.bound_right),
        );
        let held = if lo <= hi {
            self.camera.x.clamp(lo, hi)
        } else {
            self.camera.x
        };
        let target = if bound {
            crate::clamp::ordered(
                held + offset.x,
                self.stage.bound_left,
                self.stage.bound_right,
            )
        } else {
            crate::clamp::ordered(held, self.stage.bound_left, self.stage.bound_right) + offset.x
        };
        if fit.is_none() {
            self.camera.x += (target - self.camera.x) * 0.5;
            self.keep_pilots_framed(false);
        }
        let cam = &self.stage.camera;
        let top = self.effective_bound_high();
        let lowest = if cam.lowest_cap {
            self.stage.start_y.min(0.0)
        } else {
            0.0
        };
        let follow = (highest * self.stage.vertical_follow).min(lowest);
        let ty = if bound {
            (follow + offset.y).clamp(top, self.stage.bound_low.max(top))
        } else {
            follow.clamp(top, self.stage.bound_low.max(top)) + offset.y
        };
        if (ty - self.camera_target_y).abs() >= cam.vertical_follow_delta {
            self.camera_target_y = ty;
        }
        self.camera.y +=
            (self.camera_target_y - self.camera.y) * cam.y_scroll_speed.clamp(0.0, 1.0);
        self.lift_to_the_sky();
    }

    // ---------------------------------------------------------------- hits
    pub fn overlap(a: &[Box4], b: &[Box4]) -> Option<(f32, f32)> {
        if a.is_empty() || b.is_empty() {
            return None;
        }
        if a.len() > 1 || b.len() > 1 {
            let (mut ax0, mut ay0, mut ax2, mut ay2) = (a[0][0], a[0][1], a[0][2], a[0][3]);
            for x in &a[1..] {
                ax0 = ax0.min(x[0]);
                ay0 = ay0.min(x[1]);
                ax2 = ax2.max(x[2]);
                ay2 = ay2.max(x[3]);
            }
            let (mut bx0, mut by0, mut bx2, mut by2) = (b[0][0], b[0][1], b[0][2], b[0][3]);
            for y in &b[1..] {
                bx0 = bx0.min(y[0]);
                by0 = by0.min(y[1]);
                bx2 = bx2.max(y[2]);
                by2 = by2.max(y[3]);
            }
            if ax0 > bx2 || ax2 < bx0 || ay0 > by2 || ay2 < by0 {
                return None;
            }
        }
        for x in a {
            let (x0, y0, x2, y2) = (x[0], x[1], x[2], x[3]);
            for y in b {
                if x0 <= y[2] && x2 >= y[0] && y0 <= y[3] && y2 >= y[1] {
                    return Some((
                        (x0.max(y[0]) + x2.min(y[2])) * 0.5,
                        (y0.max(y[1]) + y2.min(y[3])) * 0.5,
                    ));
                }
            }
        }
        None
    }
    fn attr_match(hd: &HitDefData, spec: &str) -> bool {
        let mut it = spec.split(',');
        let s = it.next().unwrap_or("");
        let my = hd
            .attr_state
            .chars()
            .find(|c| "SCA".contains(*c))
            .unwrap_or('S');
        if !s.chars().any(|c| c.to_ascii_uppercase() == my) {
            return false;
        }
        let mut has_kinds = false;
        for raw in it {
            let k = raw.trim();
            if k.is_empty() {
                continue;
            }
            has_kinds = true;
            let kb = k.as_bytes();
            if hd.attr_kind.iter().any(|ak| {
                ak.eq_ignore_ascii_case(k)
                    || (kb.len() == 2
                        && kb[0].eq_ignore_ascii_case(&b'A')
                        && ak
                            .as_bytes()
                            .last()
                            .is_some_and(|l| l.eq_ignore_ascii_case(&kb[1])))
            }) {
                return true;
            }
        }
        !has_kinds
    }
    pub fn can_be_hit(&self, d: usize, hd: &HitDefData, side: usize, juggle_key: u32) -> bool {
        let f = &self.fighters[d];
        let team_ok = match hd.affect_team {
            'B' => true,
            'F' => f.faction == side,
            _ => f.faction != side,
        };
        if f.destroyed
            || !team_ok
            || !f.alive
            || f.ikemen.standby
            || f.helper_projectile
            || f.awaits_first_tick()
        {
            return false;
        }
        if f.move_type == 'H' {
            if hd.chain_id.is_some_and(|c| f.ghv.hit_id != c) {
                return false;
            }
            if f.ghv.hit_id >= 0 && hd.no_chain_id.contains(&Some(f.ghv.hit_id)) {
                return false;
            }
        }
        if self.round_state != 2 && !(self.round_state == 3 && f.alive && self.won_by_ko) {
            return false;
        }
        if f.state_no == 5150 || f.unhittable > 0 {
            return false;
        }
        let hf = &hd.hitflag;
        let st = f.state_type;
        if hf.contains('+') && f.move_type != 'H' {
            return false;
        }
        if hf.contains('-') && f.move_type == 'H' {
            return false;
        }
        let falling = f.move_type == 'H' && f.ghv.fall && st == 'A';
        let hf_falling = hf.contains('F') && !f.has_assert(asf::NOFALLHITFLAG);
        // air juggle budget: a falling, airborne target can only absorb `airjuggle` points of moves in a row
        if falling && f.juggle_spent(juggle_key) + hd.juggle > hd.airjuggle {
            return false;
        }
        if st == 'S' && !(hf.contains('H') || hf.contains('M')) {
            return false;
        }
        if st == 'C' && !(hf.contains('L') || hf.contains('M')) {
            return false;
        }
        if st == 'A' && !hf.contains('A') && !(falling && hf_falling) {
            return false;
        }
        if falling && !hf_falling {
            return false;
        }
        if st == 'L' && !hf.contains('D') {
            return false;
        }
        if f.not_hit_by
            .iter()
            .flatten()
            .any(|(a, t)| *t > 0 && Self::attr_match(hd, a))
        {
            return false;
        }
        if f.hit_by
            .iter()
            .flatten()
            .any(|(a, t)| *t > 0 && !Self::attr_match(hd, a))
        {
            return false;
        }
        true
    }
    fn is_guarding(&self, d: usize, hd: &HitDefData, attacker_x: f32, guard_dist: f32) -> bool {
        let f = &self.fighters[d];
        if hd.guardflag.is_empty() {
            return false;
        }
        if guard_dist > 0.0 && (attacker_x - f.pos.x).abs() > guard_dist {
            return false;
        }
        let gf = &hd.guardflag;
        let st = f.state_type;
        let blocked = match st {
            'S' => asf::NOSTANDGUARD,
            'C' => asf::NOCROUCHGUARD,
            'A' => asf::NOAIRGUARD,
            _ => 0,
        };
        if f.has_assert(blocked) {
            return false;
        }
        let ok = (st == 'S' && (gf.contains('H') || gf.contains('M')))
            || (st == 'C' && (gf.contains('L') || gf.contains('M')))
            || (st == 'A' && gf.contains('A'));
        if !ok {
            return false;
        }
        if (150..=155).contains(&f.state_no)
            && (f.hit_over_time > 0 || f.hit_pause > 0 || f.hit_shake > 0)
        {
            return true;
        }
        let can_guard = matches!(f.state_no, 120..=122 | 130..=132 | 140..=142 | 150..=155)
            || (f.ctrl && f.move_type != 'H' && !f.is_helper);
        can_guard && self.wants_guard(d, self.has_command(d, "holdback"))
    }

    fn detect_reversals(&mut self) {
        if !self.fighters.iter().any(|f| f.reversal.is_some()) {
            return;
        }
        let mut found = [(0usize, 0usize, (0.0f32, 0.0f32)); 4];
        let mut found_len = 0;
        for r in 0..self.fighters.len() {
            let fr = &self.fighters[r];
            let Some((attr, _)) = fr.reversal.as_ref() else {
                continue;
            };
            if fr.destroyed {
                continue;
            }
            fr.fill_boxes(1, &mut self.scratch_c1);
            if self.scratch_c1.is_empty() {
                continue;
            }
            for a in 0..self.fighters.len() {
                let fa = &self.fighters[a];
                if a == r
                    || fa.faction == fr.faction
                    || fa.destroyed
                    || !fa.hitdef_active
                    || fa.move_type != 'A'
                    || self.boss.is_some_and(|b| b.id == fa.id)
                {
                    continue;
                }
                let Some(hd) = fa.hitdef.as_ref() else {
                    continue;
                };
                if !Self::attr_match(hd, attr) {
                    continue;
                }
                fa.fill_boxes(1, &mut self.scratch_c2);
                if let Some(at) = Self::overlap(&self.scratch_c1, &self.scratch_c2) {
                    if found_len < found.len() {
                        found[found_len] = (r, a, at);
                        found_len += 1;
                    }
                    break;
                }
            }
        }
        for &(r, a, at) in &found[..found_len] {
            let Some((_, rd)) = self.fighters[r].reversal.take() else {
                continue;
            };
            let aid = self.fighters[a].id;
            {
                let fr = &mut self.fighters[r];
                fr.hitdef_active = false;
                if !fr.targets.iter().any(|t| t.0 == aid) {
                    fr.targets.push((aid, rd.id));
                }
            }
            self.spawn_spark(
                r,
                rd.spark_no,
                rd.spark_own,
                at.0 + rd.spark_x * self.fighters[r].facing,
                at.1 + rd.spark_y,
                false,
                false,
                1.0,
            );
            if let Some(snd) = rd.hit_sound {
                self.sound(r, snd.0, snd.1, snd.2, Some("hit"));
            }
            if rd.p2stateno >= 0 {
                let owner = if rd.p2getp1state {
                    self.fighters[r].def.clone()
                } else {
                    self.fighters[a].def.clone()
                };
                self.change_state(a, rd.p2stateno, owner);
            }
            if rd.p1stateno >= 0 {
                let d = self.fighters[r].def.clone();
                self.change_state(r, rd.p1stateno, d);
            }
            {
                let fr = &mut self.fighters[r];
                fr.move_contact = 1;
                fr.move_hit = 1;
                fr.hit_pause = rd.pause_p1;
                fr.spr_priority = rd.p1sprpriority;
            }
            let fa = &mut self.fighters[a];
            fa.hitdef_active = false;
            fa.move_reversed = 1;
            fa.hit_pause = rd.pause_p2;
            fa.spr_priority = rd.p2sprpriority;
        }
    }

    fn detect_hits(&mut self) {
        self.detect_reversals();
        self.detect_clashes();
        let mut pending = [(0usize, 0usize, (0.0f32, 0.0f32)); priority::MAX_HITS_PER_TICK];
        let mut pending_len = 0;
        for a in 0..self.fighters.len() {
            let fa = &self.fighters[a];
            if fa.destroyed
                || fa.ikemen.standby
                || !fa.hitdef_active
                || (fa.move_type != 'A' && !fa.is_helper)
            {
                continue;
            }
            let Some(hd) = fa.hitdef.as_ref() else {
                continue;
            };
            let Some(fr) = fa.frame() else { continue };
            if fr.clsn1.is_empty() {
                continue;
            }
            fa.fill_boxes(1, &mut self.scratch_c1);
            if self.scratch_c1.is_empty() {
                continue;
            }
            let juggle_key = self.juggle_source(a);
            for d in 0..self.fighters.len() {
                let fd = &self.fighters[d];
                if d == a
                    || fd.root == fa.root
                    || fa.hitdef_targets.contains(&fd.id)
                    || !self.same_lane(a, d)
                    || self.ring_misses(a, d)
                {
                    continue;
                }
                let cleave = self.lanes.active && hd.p1stateno < 0 && hd.p2stateno < 0;
                if hd.hit_once && !cleave && !fa.hitdef_targets.is_empty() {
                    continue;
                }
                if hd.p2clsncheck && fd.frame().is_none_or(|f| f.clsn2.is_empty()) {
                    continue;
                }
                if !self.can_be_hit(d, hd, fa.faction, juggle_key) {
                    continue;
                }
                fd.fill_boxes(2, &mut self.scratch_c2);
                let targets: &[Box4] = if hd.p2clsnrequire >= 0 {
                    let req = hd.p2clsnrequire as usize;
                    if req < self.scratch_c2.len() {
                        &self.scratch_c2[req..req + 1]
                    } else {
                        &[]
                    }
                } else {
                    &self.scratch_c2
                };
                if targets.is_empty() {
                    continue;
                }
                if let Some(at) = Self::overlap(&self.scratch_c1, targets) {
                    if pending_len < pending.len() {
                        pending[pending_len] = (a, d, at);
                        pending_len += 1;
                    }
                }
            }
        }
        let keep = priority::keep(self, &pending, pending_len);
        for i in 0..pending_len {
            if keep[i] {
                continue;
            }
            let a = pending[i].0;
            if !(0..pending_len).any(|j| keep[j] && pending[j].0 == a) {
                self.fighters[a].hitdef_active = false;
            }
        }
        let mut struck = [0usize; priority::MAX_HITS_PER_TICK];
        let mut struck_len = 0;
        for (idx, &(a, d, at)) in pending[..pending_len].iter().enumerate() {
            if !keep[idx] {
                continue;
            }
            let Some(hd) = self.fighters[a].hitdef.clone() else {
                continue;
            };
            let cleave = self.lanes.active && hd.p1stateno < 0 && hd.p2stateno < 0;
            if hd.hit_once && !cleave && struck[..struck_len].contains(&a) {
                continue;
            }
            let did = self.fighters[d].id;
            self.fighters[a].hitdef_targets.push(did);
            if hd.hit_once && !cleave {
                self.fighters[a].targets.retain(|t| t.0 == did);
            }
            let projectile_helper = self.fighters[a].helper_projectile;
            let contacts_before = self.fighters[a].proj_contacts.len();
            let as_projectile =
                projectile_helper.then(|| (self.fighters[a].helper_id, self.fighters[a].facing));
            self.apply_hit(a, d, &hd, at, as_projectile);
            if projectile_helper {
                self.share_projectile_helper_contacts(a, contacts_before);
            }
            if struck_len < struck.len() {
                struck[struck_len] = a;
                struck_len += 1;
            }
        }
        for &a in &struck[..struck_len] {
            if self.fighters.get(a).is_some_and(|f| {
                f.def.rules().clears_hitdef_on_strike
                    && !(self.lanes.active
                        && f.hitdef
                            .as_ref()
                            .is_some_and(|hd| hd.p1stateno < 0 && hd.p2stateno < 0))
            }) {
                self.fighters[a].hitdef_active = false;
            }
        }
    }

    fn share_projectile_helper_contacts(&mut self, a: usize, from: usize) {
        let gt = self.game_time;
        let (id, root) = (self.fighters[a].helper_id, self.fighters[a].root);
        self.fighters[a].proj_contacts.push(('c', id, gt));
        if let Some(r) = self.idx(root) {
            if r != a {
                let (src, dst) = if a < r {
                    let (l, hi) = self.fighters.split_at_mut(r);
                    (&l[a], &mut hi[0])
                } else {
                    let (l, hi) = self.fighters.split_at_mut(a);
                    (&hi[0], &mut l[r])
                };
                dst.proj_contacts
                    .extend_from_slice(&src.proj_contacts[from..]);
            }
        }
    }

    /// Is fighter `i` standing against the edge of the playable area (screen / stage bound)?
    pub fn at_corner(&self, i: usize) -> bool {
        let f = &self.fighters[i];
        let [left, right, stage_left, stage_right] = self.wall_edges();
        let lw = if f.facing > 0.0 {
            f.back_width()
        } else {
            f.front_width()
        };
        let rw = if f.facing > 0.0 {
            f.front_width()
        } else {
            f.back_width()
        };
        let (minx, maxx) = (left.max(stage_left) + lw, right.min(stage_right) - rw);
        f.pos.x <= minx + 2.0 || f.pos.x >= maxx - 2.0
    }

    pub fn apply_hit(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
    ) {
        let attacker_x = self.fighters[a].pos.x;
        let guard_dist = hd.guard_dist * self.fighters[a].lscl;
        self.apply_hit_from(a, d, hd, at, proj, attacker_x, guard_dist);
    }

    pub fn apply_hit_from(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        attacker_x: f32,
        guard_dist: f32,
    ) {
        let guarded = !self.fighters[a].has_assert(asf::UNGUARDABLE)
            && self.is_guarding(d, hd, attacker_x, guard_dist);
        let overridden = if guarded {
            None
        } else {
            self.hit_override(d, hd)
        };
        if self.ordeal_refuses(a, d, hd, at, proj, guarded)
            || self.absorb_guard_hit(a, d, hd, at, proj, guarded)
            || self.absorb_boss_hit(a, d, hd, at, proj, guarded)
            || (!guarded && self.absorb_armored_hit(a, d, hd, at, proj))
        {
            return;
        }
        let from_proj = proj.is_some();
        let a_facing = proj.map(|p| p.1).unwrap_or(self.fighters[a].facing);
        let (aid, aside, apos, aroot) = {
            let f = &self.fighters[a];
            (f.id, f.side, f.pos, f.root)
        };
        let did = self.fighters[d].id;
        let ano = self.fighters[a].player_no;
        let d_attacking = self.fighters[d].move_type == 'A';
        let mut corner_pushed = 0.0f32;
        if !from_proj {
            let fa = &mut self.fighters[a];
            fa.move_contact = 1;
            if !fa.targets.iter().any(|t| t.0 == did) {
                fa.targets.push((did, hd.id));
            }
        }
        let attack_mul = self
            .idx_hint(aroot, a)
            .map(|r| {
                self.fighters[r].effective_attack()
                    * self.fighters[r]
                        .base_def
                        .rivals
                        .attack_against(&self.fighters[d].base_def.rivals.id)
            })
            .unwrap_or(1.0);
        {
            let fd = &mut self.fighters[d];
            fd.last_hit_by = Some(aid);
            if fd.bind.as_ref().is_some_and(|b| b.kind == BindKind::Target) {
                fd.bind = None;
            }
            if !from_proj && hd.p2facing == 0 && fd.state_type != 'A' {
                fd.facing = if apos.x >= fd.pos.x { 1.0 } else { -1.0 };
            } else if hd.p2facing == 1 {
                fd.facing = -a_facing;
            } else if hd.p2facing == -1 {
                fd.facing = a_facing;
            }
            fd.hitdef_active = false;
        }
        let dir = if self.fighters[d].facing == -a_facing {
            1.0
        } else {
            -1.0
        };
        let gt = self.game_time;
        let cornered = !from_proj && self.at_corner(d);
        let d_air = self.fighters[d].state_type == 'A' || self.fighters[d].air_height() < -1.0;
        if let Some((state_no, force_air)) = overridden {
            {
                let fd = &mut self.fighters[d];
                let dmg = (hd.damage * attack_mul / fd.exposed_defence().max(0.01)).round();
                fd.ghv = GetHitVars {
                    damage: if fd.has_assert(asf::NOHITDAMAGE) {
                        0.0
                    } else {
                        dmg
                    },
                    damage_once: true,
                    hitcount: 1,
                    ..GetHitVars::default()
                };
                fd.ghv
                    .record_blow(hd, d_air, fd.state_type == 'L', dir, None);
                fd.ghv
                    .record_hitdef(hd, false, (aid, aside, ano), a_facing, proj.map(|p| p.0));
                fd.hit_shake = hd.pause_p2;
                fd.hit_over_time = fd.ghv.hittime;
                fd.slide_time = fd.ghv.slidetime;
                fd.move_type = 'H';
                if force_air {
                    fd.state_type = 'A';
                    fd.ghv.fall = true;
                }
            }
            if let Some((pid, _)) = proj {
                self.fighters[a].proj_contacts.push(('h', pid, gt));
            } else {
                let fa = &mut self.fighters[a];
                fa.move_hit = 1;
                fa.hit_pause = hd.pause_p1;
            }
            self.fighters[d].hit_overridden_at = gt;
            if !from_proj {
                self.record_move_hit(a, d, at, true, 0.0);
            }
            let dd = self.fighters[d].def.clone();
            self.change_state(d, state_no, dd);
            if hd.miss_on_override {
                let f = &self.fighters[a];
                let pos = V2 {
                    x: f.pos.x,
                    y: f.pos.y - 92.0 * f.lscl,
                };
                self.texts.push(crate::ikemen::TextItem {
                    owner: f.id,
                    id: -1,
                    text: "MISS".into(),
                    pos,
                    vel: V2 { x: 0.0, y: -1.0 },
                    scale: [1.0, 1.0],
                    color: [255, 220, 80],
                    align: 0,
                    time: 30,
                });
            }
            self.events.push(Event::Hit {
                attacker_side: aside,
                defender_side: self.fighters[d].side,
                damage: 0.0,
                guarded: false,
                heavy: false,
                attacker: self.idx(aroot).unwrap_or(a),
                defender: d,
            });
            return;
        }
        if guarded {
            let training = self.training;
            let dmg = if self.fighters[d].has_assert(asf::NOGUARDDAMAGE) || self.perfect_guard(d) {
                0.0
            } else {
                (hd.guard_damage * attack_mul).round()
            };
            let pause_p1 = hd.guard_pause_p1;
            {
                let fd = &mut self.fighters[d];
                fd.life = if hd.guard_kill && !training && !fd.has_assert(asf::NOGUARDKO) {
                    (fd.life - dmg).max(0.0)
                } else {
                    (fd.life - dmg).max(fd.life.min(1.0))
                };
                fd.received_damage += dmg;
                fd.received_hits += 1;
                let gc = fd.ghv.guardcount;
                fd.ghv = GetHitVars::default();
                let g = &mut fd.ghv;
                g.guarded = true;
                g.hittime = guard::guard_hit_time(
                    hd.guard_hit_time,
                    fd.rush.perfect == crate::rush::PERFECT_FLASH,
                );
                g.slidetime = guard::scaled_ticks(hd.guard_slide_time);
                g.ctrltime = guard::scaled_ticks(if d_air {
                    hd.air_guard_ctrl_time
                } else {
                    hd.guard_ctrl_time
                });
                g.xvel = (if fd.state_type == 'A' {
                    hd.air_guard_vel[0]
                } else {
                    hd.guard_vel
                }) * dir;
                g.yvel = if fd.state_type == 'A' {
                    hd.air_guard_vel[1]
                } else {
                    0.0
                };
                g.yaccel = hd.yaccel;
                g.damage = dmg;
                g.guardcount = gc + 1;
                g.record_hitdef(hd, true, (aid, aside, ano), a_facing, proj.map(|p| p.0));
                fd.hit_shake = guard::scaled_ticks(hd.guard_pause_p2);
                fd.hit_over_time = g.hittime;
                fd.slide_time = g.slidetime;
                fd.ctrl = false;
                fd.move_type = 'H';
            }
            if let Some((pid, _)) = proj {
                self.fighters[a].proj_contacts.push(('g', pid, gt));
            } else {
                self.fighters[a].move_guarded = 1;
                self.fighters[a].hit_pause = pause_p1;
            }
            let st = if self.fighters[d].air_height() < -1.0 {
                'A'
            } else {
                self.fighters[d].state_type
            };
            let dd = self.fighters[d].def.clone();
            self.change_state(
                d,
                if st == 'A' {
                    154
                } else if st == 'C' {
                    152
                } else {
                    150
                },
                dd,
            );
            let point_mul = attack_mul / self.fighters[d].effective_defence().max(0.01);
            crate::ikemen::life::apply_hit_points(self, d, hd, true, point_mul);
            crate::ikemen::life::enter_stun_states(self, d, true);
            self.add_power(a, hd.guard_get_power);
            self.add_power(d, hd.guard_give_power);
            guard::apply_perfect_guard_reward(self, d);
            self.spawn_spark(
                a,
                hd.guard_spark_no,
                hd.guard_spark_own,
                at.0,
                at.1,
                true,
                false,
                hd.spark_scale,
            );
            if let Some(s) = hd.guard_sound {
                self.sound(a, s.0, s.1, s.2, Some("guard"));
            }
            if cornered
                && self.fighters[a].def.rules().hitdef_corner_push
                && !self.fighters[a].has_assert(asf::NOCORNERPUSH)
            {
                corner_pushed = if d_air {
                    hd.air_guard_corner_push
                } else {
                    hd.guard_corner_push
                };
                self.fighters[a].vel.x = corner_pushed;
            }
        } else {
            let training = self.training;
            let was_hit = self.fighters[d].move_type == 'H';
            let prev_hc = if was_hit {
                self.fighters[d].ghv.hitcount
            } else {
                0
            };
            let scale = if self.fighters[a].def.rules().combo_damage_scaling {
                combo_scale_for(prev_hc, hd.attr_kind.iter().any(|k| k.starts_with('H')))
            } else {
                1.0
            };
            let mut dmg = (hd.damage * attack_mul * scale
                / self.fighters[d].exposed_defence().max(0.01))
            .round();
            if hd.damage > 0.0 {
                dmg = dmg.max(1.0);
            }
            if self.fighters[d].has_assert(asf::NOHITDAMAGE) {
                dmg = 0.0;
            }
            let prev_fall = self.fighters[d].ghv.fall;
            let standing_push = self.standing_push(a, d, hd, dmg, was_hit);
            let ko_global_off = self.global_asserts & gsf::GLOBALNOKO != 0 || self.ring_out;
            if was_hit
                && prev_fall
                && (self.fighters[d].state_type == 'A' || self.fighters[d].air_height() < -1.0)
            {
                {
                    let key = self.juggle_source(a);
                    self.fighters[d].add_juggle(key, hd.juggle);
                }
            }
            {
                let fd = &mut self.fighters[d];
                let mut nl = fd.life - dmg;
                if (!hd.kill || training) && nl < 1.0 {
                    nl = fd.life.min(1.0);
                }
                fd.life = nl.max(0.0);
                fd.received_damage += dmg;
                fd.received_hits += 1;
                if hd.unhittable_time > 0 {
                    fd.unhittable = fd.unhittable.max(hd.unhittable_time);
                }
                let air = fd.state_type == 'A' || fd.air_height() < -1.0;
                let down = fd.state_type == 'L';
                fd.ghv = GetHitVars::default();
                let g = &mut fd.ghv;
                g.record_blow(hd, air, down, dir, standing_push);
                g.attacker_id = aid;
                g.damage = dmg;
                g.hitcount = prev_hc + 1;
                g.fall = standing_push.is_none()
                    && !hd.force_no_fall
                    && (g.fall || (was_hit && prev_fall));
                g.record_hitdef(hd, false, (aid, aside, ano), a_facing, proj.map(|p| p.0));
                let ko_disabled = ko_global_off || fd.asserts & asf::NOKO != 0;
                if fd.life <= 0.0 && !ko_disabled {
                    if fd.asserts & asf::NOKOFALL == 0 {
                        g.fall = true;
                    }
                    if g.yvel == 0.0 && fd.asserts & asf::NOKOVELOCITY == 0 {
                        g.yvel = -5.0 * fd.lscl;
                        g.xvel = g.xvel.min(-2.5 * fd.lscl);
                    }
                    fd.alive = false;
                }
                fd.hit_shake = hd.pause_p2;
                fd.hit_over_time = fd.ghv.hittime;
                fd.slide_time = fd.ghv.slidetime;
                fd.fall_time = 0;
                fd.ctrl = false;
                fd.move_type = 'H';
                fd.spr_priority = hd.p2sprpriority;
            }
            if let Some((pid, _)) = proj {
                self.fighters[a].proj_contacts.push(('h', pid, gt));
            } else {
                let fa = &mut self.fighters[a];
                fa.move_hit = 1;
                fa.move_countered = d_attacking as i32;
                fa.hit_count += hd.num_hits;
                if !fa.uniq_hit_keys.contains(&(did, hd.id)) {
                    fa.uniq_hit_keys.push((did, hd.id));
                    fa.uniq_hit_count += 1;
                }
                fa.hit_pause = hd.pause_p1;
                fa.spr_priority = hd.p1sprpriority;
            }
            let st = if self.fighters[d].air_height() < -1.0 && self.fighters[d].state_type != 'L' {
                'A'
            } else {
                self.fighters[d].state_type
            };
            if hd.p2stateno >= 0 {
                let owner = if hd.p2getp1state {
                    self.fighters[a].def.clone()
                } else {
                    self.fighters[d].def.clone()
                };
                let giver = if hd.p2getp1state {
                    Some(self.fighters[a].id)
                } else {
                    None
                };
                self.change_state(d, hd.p2stateno, owner);
                if giver.is_some() {
                    self.fighters[d].state_giver = giver;
                }
            } else {
                let dd = self.fighters[d].def.clone();
                let no = if st == 'A' || st == 'L' {
                    5020
                } else if st == 'C' && !hd.forcestand {
                    5010
                } else {
                    5000
                };
                self.change_state(d, no, dd);
            }
            let point_mul = attack_mul * scale / self.fighters[d].exposed_defence().max(0.01);
            crate::ikemen::life::apply_hit_points(self, d, hd, false, point_mul);
            if hd.p2stateno < 0 {
                crate::ikemen::life::enter_stun_states(self, d, false);
            }
            if hd.p1stateno >= 0 && !from_proj {
                let ad = self.fighters[a].def.clone();
                self.change_state(a, hd.p1stateno, ad);
            }
            self.add_power(a, hd.get_power);
            self.add_power(d, hd.give_power);
            if self.first_attack.is_none() {
                self.first_attack = Some(aside);
            }
            if let Some(r) = self.idx(aroot) {
                let did = self.fighters[d].id;
                let fr = &mut self.fighters[r];
                fr.drain_with_gift(dmg);
                let chained = was_hit && fr.combo_target == Some(did) && fr.combo_timer > 0;
                fr.combo_count = prev_hc + 1;
                fr.combo_damage = if chained { fr.combo_damage + dmg } else { dmg };
                fr.combo_target = Some(did);
                fr.combo_timer = COMBO_WINDOW;
                if fr.asserts & asf::NOSCORE == 0 {
                    fr.score += hd.score[0] as f64;
                    fr.score_total += hd.score[0] as f64;
                }
            }
            if self.fighters[d].asserts & asf::NOSCORE == 0 {
                self.fighters[d].score += hd.score[1] as f64;
                self.fighters[d].score_total += hd.score[1] as f64;
            }
            let heavy = hd.animtype >= 2 || dmg >= 70.0;
            self.spawn_spark(
                a,
                hd.spark_no,
                hd.spark_own,
                at.0,
                at.1,
                false,
                heavy,
                hd.spark_scale,
            );
            if let Some(s) = hd.hit_sound {
                self.sound(
                    a,
                    s.0,
                    s.1,
                    s.2,
                    Some(if heavy { "hitheavy" } else { "hit" }),
                );
            }
            if hd.env_shake.time > 0 {
                self.shake_with_dir(
                    hd.env_shake.time,
                    hd.env_shake.freq,
                    hd.env_shake.ampl,
                    hd.env_shake.phase,
                    hd.env_shake.dir,
                );
            }
            if let Some(p) = hd.target_palfx.clone() {
                self.fighters[d].palfx = Some(p);
            }
            if cornered
                && self.fighters[a].def.rules().hitdef_corner_push
                && !self.fighters[a].has_assert(asf::NOCORNERPUSH)
            {
                corner_pushed = if st == 'L' {
                    hd.down_corner_push
                } else if d_air {
                    hd.air_corner_push
                } else {
                    hd.ground_corner_push
                };
                self.fighters[a].vel.x = corner_pushed;
            }
            self.place_target(a, d, hd);
            let droot = self.fighters[d].root;
            self.explods.retain(|e| {
                !(e.remove_on_get_hit
                    && self
                        .fighters
                        .iter()
                        .any(|f| f.id == e.owner && f.root == droot))
            });
        }
        // cornered defenders push the attacker back instead of absorbing all the knock-back (SF/Tekken/GG behaviour)
        if !from_proj
            && self.fighters[a].def.rules().engine_corner_push
            && self.fighters[a].state_type != 'A'
            && !self.fighters[a].has_assert(asf::NOCORNERPUSH)
            && self.at_corner(d)
        {
            let push = corner_push(self.fighters[d].ghv.xvel);
            let away = if apos.x <= self.fighters[d].pos.x {
                -1.0
            } else {
                1.0
            };
            self.fighters[a].pos.x += away * push;
            self.corner_pushes += 1;
        }
        if !from_proj {
            self.record_move_hit(a, d, at, false, corner_pushed);
        }
        self.ring_out_launch(d, guarded);
        let dmg = self.fighters[d].ghv.damage;
        self.events.push(Event::Hit {
            attacker_side: aside,
            defender_side: self.fighters[d].side,
            damage: dmg,
            guarded,
            heavy: hd.animtype >= 2,
            attacker: self.idx(aroot).unwrap_or(a),
            defender: d,
        });
    }

    fn record_move_hit(
        &mut self,
        a: usize,
        d: usize,
        at: (f32, f32),
        overridden: bool,
        corner_push: f32,
    ) {
        let (did, dno) = (
            self.fighters[d].id as i32,
            self.fighters[d].player_no as i32,
        );
        let hit_time = self.game_time;
        let fa = &mut self.fighters[a];
        let l = fa.lscl;
        fa.move_hit_var = crate::fighter::MoveHitVars {
            target_id: did,
            target_no: dno,
            spark_x: (at.0 - fa.pos.x) * fa.facing / l,
            spark_y: (at.1 - fa.pos.y) / l,
            corner_push: corner_push / l,
            hit_time,
            overridden,
        };
    }

    fn place_target(&mut self, a: usize, d: usize, hd: &HitDefData) {
        let (ax, ay, af) = {
            let f = &self.fighters[a];
            (f.pos.x, f.pos.y, f.facing)
        };
        let fd = &mut self.fighters[d];
        if let Some(s) = hd.snap {
            fd.pos.x = ax + s.x * af;
            fd.pos.y = ay + s.y;
            return;
        }
        let mut rel = [(fd.pos.x - ax) * af, fd.pos.y - ay];
        for k in 0..2 {
            if let Some(lo) = hd.min_dist[k] {
                rel[k] = rel[k].max(lo);
            }
            if let Some(hi) = hd.max_dist[k] {
                rel[k] = rel[k].min(hi);
            }
        }
        fd.pos.x = ax + rel[0] * af;
        if hd.min_dist[1].is_some() || hd.max_dist[1].is_some() {
            fd.pos.y = ay + rel[1];
        }
    }

    // ---------------------------------------------------------------- effects
    pub(crate) fn sound(
        &mut self,
        i: usize,
        g: i32,
        n: i32,
        own: bool,
        builtin: Option<&'static str>,
    ) {
        let pan = crate::sctrl::sound_pan(self, i, 0.0, false);
        let f = &self.fighters[i];
        self.events.push(Event::Sound {
            def: if own { Some(f.def.clone()) } else { None },
            group: g,
            index: n,
            own,
            volume: 1.0,
            channel: -1,
            owner: f.id,
            builtin,
            pan,
            looping: false,
            freq_mul: 1.0,
            low_priority: false,
            stop_on_get_hit: false,
            stop_on_change_state: false,
            loop_start: 0,
            loop_end: 0,
            loop_count: 0,
        });
    }
    pub fn do_shake(&mut self, t: i32, ampl: f32) {
        self.shake(t, 60.0, -ampl.abs(), 0.0);
    }
    pub fn shake(&mut self, t: i32, freq: f32, ampl: f32, phase: f32) {
        if t <= 0 {
            return;
        }
        self.shake_time = t;
        self.shake_elapsed = 0;
        self.shake_freq = freq;
        self.shake_phase = phase;
        self.shake_ampl = if ampl != 0.0 { ampl } else { -4.0 };
    }
    pub fn shake_with_dir(&mut self, t: i32, freq: f32, ampl: f32, phase: f32, dir: u8) {
        self.shake_dir = dir.min(2);
        self.shake(t, freq, ampl, phase);
    }
    /// `dir`: 0 = both axes (default), 1 = horizontal only, 2 = vertical only.
    pub fn shake_horizontal(&self) -> bool {
        self.shake_dir != 2
    }
    pub fn shake_vertical(&self) -> bool {
        self.shake_dir != 1
    }
    pub fn shake_offset(&self) -> f32 {
        if self.shake_time <= 0 {
            return 0.0;
        }
        let decay = 1.0 - self.shake_elapsed as f32 / (self.shake_elapsed + self.shake_time) as f32;
        self.shake_ampl
            * decay
            * (self.shake_phase + self.shake_freq * self.shake_elapsed as f32)
                .to_radians()
                .sin()
    }

    fn make_explod(
        &self,
        owner: &Fighter,
        def: Arc<CharDef>,
        anim: i32,
        x: f32,
        y: f32,
        lscl: f32,
    ) -> Explod {
        Explod {
            owner: owner.id,
            id: -1,
            cur: AnimCursor::new(def, anim),
            pos: V2 { x, y },
            vel: V2::default(),
            accel: V2::default(),
            facing: owner.facing,
            vfacing: 1.0,
            bind_time: 0,
            bind_to: None,
            bind_off: V2::default(),
            remove_time: -2,
            time: 0,
            spr_priority: 5,
            on_top: true,
            under: false,
            scale: [1.0, 1.0],
            add: false,
            remove_on_get_hit: false,
            super_move: 0,
            pause_move: 0,
            lscl,
            ignore_hit_pause: true,
            screen: false,
            alpha: 1.0,
            angle: 0.0,
            own_pal: true,
            shadow: None,
            drift: Default::default(),
        }
    }
    pub fn spawn_spark(
        &mut self,
        a: usize,
        no: i32,
        own: bool,
        x: f32,
        y: f32,
        guard: bool,
        heavy: bool,
        scale: f32,
    ) {
        let f = &self.fighters[a];
        if own && f.def.anims.contains_key(&no) {
            let mut e = self.make_explod(f, f.def.clone(), no, x, y, f.lscl);
            e.scale = [scale, scale];
            self.push_explod(e, a);
            return;
        }
        let Some(fx) = self.fx.clone() else { return };
        let mut n = if guard {
            40
        } else if heavy {
            2
        } else {
            no
        };
        if !fx.anims.contains_key(&n) {
            n = if guard {
                40
            } else if heavy {
                2
            } else {
                0
            };
        }
        if !fx.anims.contains_key(&n) {
            return;
        }
        let mut e = self.make_explod(f, fx, n, x, y, 1.0);
        e.scale = [scale, scale];
        self.push_explod(e, a);
    }
    pub fn spawn_fx(&mut self, i: usize, no: i32, x: f32, y: f32, under: bool) {
        let Some(fx) = self.fx.clone() else { return };
        let n = if fx.anims.contains_key(&no) { no } else { 0 };
        let mut e = self.make_explod(&self.fighters[i], fx, n, x, y, 1.0);
        e.under = under;
        e.on_top = !under;
        self.push_explod(e, i);
    }
    pub fn spawn_super_fx(&mut self, i: usize, ox: f32, oy: f32, own_anim: i32) {
        let f = &self.fighters[i];
        let (def, no, l) = if own_anim >= 0 {
            (f.def.clone(), own_anim, f.lscl)
        } else {
            match self.fx.clone() {
                Some(fx) => (fx, 30, 1.0),
                None => return,
            }
        };
        if !def.anims.contains_key(&no) {
            return;
        }
        let mut e = self.make_explod(f, def, no, f.pos.x + ox * f.facing, f.pos.y + oy, l);
        e.super_move = 9999;
        e.add = true;
        self.push_explod(e, i);
    }
    pub fn spawn_dust(&mut self, i: usize, x: f32, y: f32) {
        let Some(fx) = self.fx.clone() else { return };
        if !fx.anims.contains_key(&120) || self.fighters[i].has_assert(asf::NOMAKEDUST) {
            return;
        }
        let mut e = self.make_explod(&self.fighters[i], fx, 120, x, y, 1.0);
        e.on_top = false;
        e.spr_priority = -3;
        self.push_explod(e, i);
    }

    pub fn spawn_explod(&mut self, i: usize, sc: &Controller) {
        if !self.explod_room(i) {
            return;
        }
        let num = |m: &Match, k: &str, d: f64, idx: usize| m.num(i, sc, k, d, idx) as f32;
        let (anim_value, anim_own) =
            crate::value_ref::eval(self, i, sc.raw("anim").unwrap_or("0"), true);
        let from_fx = !anim_own;
        let anim_no = anim_value as i32;
        let f = &self.fighters[i];
        let def = if from_fx {
            match self.fx.clone() {
                Some(x) => x,
                None => return,
            }
        } else {
            f.def.clone()
        };
        if !def.anims.contains_key(&anim_no) {
            return;
        }
        let postype = sc.raw("postype").unwrap_or("p1").to_ascii_lowercase();
        let screen_space = matches!(postype.as_str(), "front" | "back" | "left" | "right");
        let l = if screen_space
            || f.def.covers_view(
                anim_no,
                num(self, "scale", 1.0, 0),
                num(self, "scale", 1.0, 1),
            ) {
            f.lscl / f.def.fit
        } else {
            f.lscl
        };
        let (mut px, mut py) = (num(self, "pos", 0.0, 0) * l, num(self, "pos", 0.0, 1) * l);
        let (rx, ry) = (
            num(self, "random", 0.0, 0) * l,
            num(self, "random", 0.0, 1) * l,
        );
        if rx != 0.0 {
            px += (self.random() - 0.5) * rx;
        }
        if ry != 0.0 {
            py += (self.random() - 0.5) * ry;
        }
        let f = &self.fighters[i];
        let fac = if num(self, "facing", 1.0, 0) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let ExplodAnchor {
            x,
            y,
            facing,
            bind_to,
        } = self.explod_anchor(i, &postype, px, py, fac);
        let lscl = if from_fx { 1.0 } else { l };
        let mut e = self.make_explod(f, def, anim_no, x, y, lscl);
        e.id = num(self, "id", -1.0, 0) as i32;
        e.facing = facing;
        e.vfacing = if num(self, "vfacing", 1.0, 0) < 0.0 {
            -1.0
        } else {
            1.0
        };
        e.vel = if sc.has("vel", 0) {
            V2 {
                x: num(self, "vel", 0.0, 0) * l,
                y: num(self, "vel", 0.0, 1) * l,
            }
        } else {
            V2 {
                x: num(self, "velocity", 0.0, 0) * l,
                y: num(self, "velocity", 0.0, 1) * l,
            }
        };
        e.accel = V2 {
            x: num(self, "accel", 0.0, 0) * l,
            y: num(self, "accel", 0.0, 1) * l,
        };
        e.bind_time = num(self, "bindtime", 0.0, 0) as i32;
        if e.bind_time != 0 {
            e.bind_to = bind_to;
            e.bind_off = V2 { x: px, y: py };
        }
        e.remove_time = num(self, "removetime", -2.0, 0) as i32;
        e.spr_priority = num(self, "sprpriority", 0.0, 0) as i32;
        (e.on_top, e.under) = spawn::explod_layers(
            num(self, "ontop", 0.0, 0) as f64,
            num(self, "layerno", 0.0, 0) as f64,
            num(self, "under", 0.0, 0) != 0.0,
        );
        e.shadow = spawn::cast_shadow(sc.raw("shadow"));
        e.scale = [num(self, "scale", 1.0, 0), num(self, "scale", 1.0, 1)];
        e.remove_on_get_hit = num(self, "removeongethit", 0.0, 0) != 0.0;
        e.super_move = num(
            self,
            "supermove",
            num(self, "supermovetime", 0.0, 0) as f64,
            0,
        ) as i32;
        e.pause_move = num(
            self,
            "pausemove",
            num(self, "pausemovetime", 0.0, 0) as f64,
            0,
        ) as i32;
        e.add = sc
            .raw("trans")
            .is_some_and(|t| t.to_ascii_lowercase().starts_with("add"));
        e.alpha = (num(self, "alpha", 256.0, 0) as f32).clamp(0.0, 256.0) / 256.0;
        e.angle = num(self, "angle", 0.0, 0) as f32;
        e.own_pal = num(self, "ownpal", 0.0, 0) != 0.0;
        e.ignore_hit_pause = num(self, "ignorehitpause", 1.0, 0) != 0.0;
        e.screen = screen_space
            || sc
                .raw("space")
                .is_some_and(|s| s.trim().eq_ignore_ascii_case("screen"));
        if e.screen && !screen_space {
            e.pos.x -= self.camera.x;
            e.pos.y -= self.camera.y;
            e.bind_to = None;
        }
        self.push_explod(e, i);
    }

    fn update_explods(&mut self, paused: bool) {
        if self.explods.is_empty() {
            return;
        }
        let ps = self.pause.as_ref().map(|p| p.is_super);
        let mut f_info = [(0u32, false, V2::default(), 0.0f32); 8];
        let f_len = self.fighters.len().min(8);
        for i in 0..f_len {
            let f = &self.fighters[i];
            f_info[i] = (f.id, f.hit_pause > 0 || f.hit_shake > 0, f.pos, f.facing);
        }
        let info = &f_info[..f_len];
        let all_in_info = self.fighters.len() <= 8;
        let fighters = &self.fighters;
        self.explods.retain_mut(|e| {
            if paused {
                let allowed = if ps == Some(true) {
                    e.super_move > 0
                } else {
                    e.pause_move > 0
                };
                if !allowed {
                    return true;
                }
                if ps == Some(true) {
                    e.super_move -= 1;
                } else {
                    e.pause_move -= 1;
                }
            }
            let owner_hit_pause = if all_in_info {
                info.iter()
                    .find(|i| i.0 == e.owner)
                    .map(|i| i.1)
                    .unwrap_or(false)
            } else {
                fighters
                    .iter()
                    .find(|f| f.id == e.owner)
                    .is_some_and(|f| f.hit_pause > 0 || f.hit_shake > 0)
            };
            if owner_hit_pause && !e.ignore_hit_pause {
                return true;
            }
            let bound = if e.screen {
                None
            } else if all_in_info {
                e.bind_to
                    .and_then(|b| info.iter().find(|i| i.0 == b))
                    .map(|i| (i.2, i.3))
            } else {
                e.bind_to
                    .and_then(|b| fighters.iter().find(|f| f.id == b))
                    .map(|f| (f.pos, f.facing))
            };
            e.time += 1;
            e.cur.advance();
            match bound {
                Some(b) if e.bind_time > 0 || e.bind_time == -1 => {
                    e.pos.x = b.0.x + e.bind_off.x * b.1;
                    e.pos.y = b.0.y + e.bind_off.y;
                    if e.bind_time > 0 {
                        e.bind_time -= 1;
                    }
                }
                _ => {
                    e.pos.x += e.vel.x * e.facing;
                    e.pos.y += e.vel.y;
                    e.vel.x += e.accel.x;
                    e.vel.y += e.accel.y;
                }
            }
            match e.remove_time {
                -2 => !e.cur.done(),
                -1 => true,
                t => e.time < t,
            }
        });
    }

    pub fn spawn_helper(&mut self, i: usize, sc: &Controller) {
        if !self.helper_room(i) {
            return;
        }
        let num = |m: &Match, k: &str, d: f64, idx: usize| m.num(i, sc, k, d, idx) as f32;
        let root_i = self.idx(self.fighters[i].root).unwrap_or(i);
        let (root_id, root_def, root_ai, root_life_max) = {
            let r = &self.fighters[root_i];
            (r.id, r.def.clone(), r.ai_level, r.life_max)
        };
        let f = &self.fighters[i];
        let id = self.next_id;
        let mut h = Fighter::new(id, root_def, f.side, f.player_no);
        h.faction = f.faction;
        h.lscl = f.lscl;
        h.is_helper = true;
        h.helper_id = self.num(i, sc, "id", 0.0, 0) as i32;
        h.ikemen.helper_name = sc.raw("name").map(|s| s.trim().trim_matches('"').into());
        h.parent = Some(f.id);
        h.root = root_id;
        h.key_ctrl = num(self, "keyctrl", 0.0, 0) != 0.0;
        h.pause_move_time = if num(self, "pausemove", 0.0, 0) != 0.0 {
            999_999
        } else {
            num(self, "pausemovetime", 0.0, 0) as i32
        };
        h.pause_bool = num(self, "pausebool", 0.0, 0) != 0.0;
        h.super_move_time = if num(self, "supermove", 0.0, 0) != 0.0 {
            999_999
        } else {
            num(self, "supermovetime", 0.0, 0) as i32
        };
        if sc.has("sprpriority", 0) {
            h.spr_priority = num(self, "sprpriority", 0.0, 0) as i32;
        }
        h.preserve = num(self, "preserve", 0.0, 0) != 0.0;
        h.inherit_juggle = num(self, "inheritjuggle", 0.0, 0).clamp(0.0, 2.0) as u8;
        h.own_pal = num(self, "ownpal", 0.0, 0) != 0.0;
        let helper_type = sc
            .raw("helpertype")
            .map(|t| t.trim().to_ascii_lowercase())
            .unwrap_or_default();
        h.helper_player = helper_type == "player";
        h.helper_projectile = helper_type == "projectile";
        h.own_projectile = num(self, "ownprojectile", 0.0, 0) != 0.0;
        h.own_clsn_scale = num(self, "ownclsnscale", 0.0, 0) != 0.0;
        if !h.own_clsn_scale {
            h.size_overrides = f.size_overrides.clone();
        }
        for (name, _) in &sc.params {
            if !name.starts_with("size.") {
                continue;
            }
            let Some(e) = sc.param(name).and_then(|p| p.exprs.first()) else {
                continue;
            };
            let v = self.ev(i, e) as f32;
            if v.is_nan() {
                continue;
            }
            match h.size_overrides.iter_mut().find(|(n, _)| n == name) {
                Some(slot) => slot.1 = v,
                None => h.size_overrides.push((name.clone(), v)),
            }
        }
        h.pal_no = f.pal_no;
        h.ai_level = root_ai;
        h.life = root_life_max;
        h.life_max = root_life_max;
        let postype = sc.raw("postype").unwrap_or("p1").to_ascii_lowercase();
        let (px, py) = (
            num(self, "pos", 0.0, 0) * f.lscl,
            num(self, "pos", 0.0, 1) * f.lscl,
        );
        let fac = if num(self, "facing", 1.0, 0) < 0.0 {
            -1.0
        } else {
            1.0
        };
        h.facing = f.facing * fac;
        h.pos = match postype.as_str() {
            "p2" => {
                let e = self.enemy(i, 0).unwrap_or(i);
                let fe = &self.fighters[e];
                V2 {
                    x: fe.pos.x + px * fe.facing,
                    y: fe.pos.y + py,
                }
            }
            "front" | "back" | "left" | "right" => {
                let edge = match postype.as_str() {
                    "left" => -1.0,
                    "right" => 1.0,
                    "front" => f.facing,
                    _ => -f.facing,
                };
                V2 {
                    x: self.camera.x + edge * self.view_w / 2.0 + px,
                    y: py,
                }
            }
            _ => V2 {
                x: f.pos.x + px * f.facing,
                y: f.pos.y + py,
            },
        };
        h.state_no = 0;
        h.ctrl = false;
        let owner = if Arc::ptr_eq(&f.st_def, &f.def) {
            h.def.clone()
        } else {
            f.st_def.clone()
        };
        let st = self.num(i, sc, "stateno", 0.0, 0) as i32;
        self.next_id += 1;
        self.fighters.push(h);
        let hi = self.fighters.len() - 1;
        self.change_state(hi, st, owner);
    }
    pub fn destroy_helper(&mut self, i: usize) {
        if !self.fighters[i].is_helper {
            return;
        }
        let id = self.fighters[i].id;
        self.fighters[i].destroyed = true;
        self.fighters.remove(i);
        for e in self.explods.iter_mut() {
            if e.bind_to == Some(id) {
                e.bind_to = None;
            }
        }
    }

    pub fn spawn_projectile(&mut self, i: usize, sc: &Controller) {
        if !self.projectile_room(i) {
            return;
        }
        let num = |m: &Match, k: &str, d: f64, idx: usize| m.num(i, sc, k, d, idx) as f32;
        let f = &self.fighters[i];
        let anim = self.num(i, sc, "projanim", 0.0, 0) as i32;
        if !f.def.anims.contains_key(&anim) {
            return;
        }
        let hd = crate::hitdef::build(self, i, sc);
        let f = &self.fighters[i];
        let (ox, oy) = (
            num(self, "offset", 0.0, 0) * f.lscl,
            num(self, "offset", 0.0, 1) * f.lscl,
        );
        let (mut x, mut y) = (f.pos.x + ox * f.facing, f.pos.y + oy);
        if sc
            .raw("postype")
            .is_some_and(|p| p.trim().eq_ignore_ascii_case("p2"))
        {
            if let Some(e) = self.enemy(i, 0) {
                x = self.fighters[e].pos.x + ox * f.facing;
                y = self.fighters[e].pos.y + oy;
            }
        }
        let has = |k: &str| sc.has(k, 0);
        let hit_anim = if has("projhitanim") {
            num(self, "projhitanim", -1.0, 0) as i32
        } else {
            -1
        };
        let p = Projectile {
            owner: f.id,
            side: f.side,
            faction: f.faction,
            teamside: f.side,
            root: f.root,
            tally: f.projectile_tally_id(),
            id: self.num(i, sc, "projid", 0.0, 0) as i32,
            cur: AnimCursor::new(f.def.clone(), anim),
            hit_anim,
            rem_anim: if has("projremanim") {
                num(self, "projremanim", -1.0, 0) as i32
            } else {
                hit_anim
            },
            cancel_anim: if has("projcancelanim") {
                num(self, "projcancelanim", -1.0, 0) as i32
            } else {
                -1
            },
            pos: V2 { x, y },
            vel: V2 {
                x: num(self, "velocity", 0.0, 0) * f.lscl,
                y: num(self, "velocity", 0.0, 1) * f.lscl,
            },
            accel: V2 {
                x: num(self, "accel", 0.0, 0) * f.lscl,
                y: num(self, "accel", 0.0, 1) * f.lscl,
            },
            vel_mul: V2 {
                x: num(self, "velmul", 1.0, 0),
                y: num(self, "velmul", 1.0, 1),
            },
            rem_vel: V2 {
                x: num(self, "remvelocity", 0.0, 0) * f.lscl,
                y: num(self, "remvelocity", 0.0, 1) * f.lscl,
            },
            facing: f.facing,
            hits: num(self, "projhits", 1.0, 0) as i32,
            miss_time: num(self, "projmisstime", 0.0, 0) as i32,
            miss_cd: 0,
            priority: num(self, "projpriority", 1.0, 0) as i32,
            spr_priority: num(self, "projsprpriority", 3.0, 0) as i32,
            edge_bound: num(self, "projedgebound", 40.0, 0) * f.lscl,
            height_bound: [
                self.projectile_ceiling(i, num(self, "projheightbound", -240.0, 0) * f.lscl),
                num(self, "projheightbound", 1.0, 1) * f.lscl,
            ],
            remove_time: num(self, "projremovetime", -1.0, 0) as i32,
            time: 0,
            guard_dist: hd.guard_dist * f.lscl,
            hitdef: hd,
            dying: false,
            scale: [
                num(self, "projscale", 1.0, 0),
                num(self, "projscale", 1.0, 1),
            ],
            remove: false,
            lscl: f.lscl,
            remove_on_hit: num(self, "projremove", 1.0, 0) != 0.0,
            stage_bound: num(self, "projstagebound", 40.0, 0) * f.lscl,
            super_move: num(self, "supermovetime", 0.0, 0) as i32,
            pause_move: num(self, "pausemovetime", 0.0, 0) as i32,
            shadow: spawn::cast_shadow(sc.raw("projshadow")),
            drift: Default::default(),
        };
        self.projectiles.push(p);
    }
    fn push_proj_boxes(p: &Projectile, kind: u8, out: &mut Vec<Box4>) {
        let Some(fr) = p.cur.frame() else { return };
        let list = if kind == 1 { &fr.clsn1 } else { &fr.clsn2 };
        let (sx, sy, flip) = (p.lscl * p.scale[0], p.lscl * p.scale[1], p.facing < 0.0);
        out.reserve(list.len());
        for b in list {
            let (mut x1, mut x2) = (b[0] * sx, b[2] * sx);
            if flip {
                let t = -x2;
                x2 = -x1;
                x1 = t;
            }
            out.push([
                p.pos.x + x1,
                p.pos.y + b[1] * sy,
                p.pos.x + x2,
                p.pos.y + b[3] * sy,
            ]);
        }
    }
    pub fn proj_boxes(p: &Projectile, kind: u8) -> Vec<Box4> {
        let mut out = Vec::new();
        Self::push_proj_boxes(p, kind, &mut out);
        out
    }
    fn kill_proj(p: &mut Projectile, anim: i32) {
        if anim >= 0 && p.cur.def.anims.contains_key(&anim) {
            p.cur = AnimCursor::new(p.cur.def.clone(), anim);
            p.dying = true;
        } else {
            p.remove = true;
        }
    }
    fn update_projectiles(&mut self, paused: bool) {
        if self.projectiles.is_empty() {
            return;
        }
        let super_pause = self.pause.as_ref().is_some_and(|p| p.is_super);
        let [left, right, stage_l, stage_r] = self.wall_edges();

        let mut frozen_buf = [false; 64];
        let n = self.projectiles.len();
        let use_stack = n <= frozen_buf.len();
        let mut frozen_heap = if !use_stack { vec![false; n] } else { vec![] };
        let clash = self.beam_clash;
        for (k, p) in self.projectiles.iter_mut().enumerate() {
            if paused {
                let budget = if super_pause {
                    &mut p.super_move
                } else {
                    &mut p.pause_move
                };
                if *budget <= 0 {
                    if use_stack {
                        frozen_buf[k] = true;
                    } else {
                        frozen_heap[k] = true;
                    }
                    continue;
                }
                *budget -= 1;
            }
            p.cur.advance();
            if clash.is_some_and(|c| c.holds(p)) {
                continue;
            }
            p.time += 1;
            if p.dying {
                p.pos.x += p.rem_vel.x * p.facing;
                p.pos.y += p.rem_vel.y;
                if p.cur.done() || p.cur.a().is_none_or(|a| a.total_time < 0) {
                    p.remove = true;
                }
                continue;
            }
            p.pos.x += p.vel.x * p.facing;
            p.pos.y += p.vel.y;
            p.vel.x = p.vel.x * p.vel_mul.x + p.accel.x;
            p.vel.y = p.vel.y * p.vel_mul.y + p.accel.y;
            if p.miss_cd > 0 {
                p.miss_cd -= 1;
            }
            if p.pos.x < left - p.edge_bound || p.pos.x > right + p.edge_bound {
                p.remove = true;
            }
            if p.pos.x < stage_l - p.stage_bound || p.pos.x > stage_r + p.stage_bound {
                p.remove = true;
            }
            if p.pos.y < p.height_bound[0] || p.pos.y > p.height_bound[1] {
                p.remove = true;
            }
            if p.remove_time >= 0 && p.time >= p.remove_time {
                let a = p.rem_anim;
                Self::kill_proj(p, a);
            }
        }
        let is_frozen = |idx: usize| {
            if use_stack {
                frozen_buf[idx]
            } else {
                frozen_heap[idx]
            }
        };
        let mut c1 = std::mem::take(&mut self.scratch_c1);
        let mut c2 = std::mem::take(&mut self.scratch_c2);
        for a in 0..n {
            for b in (a + 1)..n {
                if is_frozen(a) || is_frozen(b) {
                    continue;
                }
                let (pa, pb) = (&self.projectiles[a], &self.projectiles[b]);
                if pa.dying
                    || pb.dying
                    || pa.remove
                    || pb.remove
                    || pa.faction == pb.faction
                    || self.beam_clash.is_some_and(|c| c.holds(pa) || c.holds(pb))
                {
                    continue;
                }
                c1.clear();
                Self::push_proj_boxes(pa, 1, &mut c1);
                Self::push_proj_boxes(pa, 2, &mut c1);
                c2.clear();
                Self::push_proj_boxes(pb, 1, &mut c2);
                Self::push_proj_boxes(pb, 2, &mut c2);
                if Self::overlap(&c1, &c2).is_some() {
                    if self.start_beam_clash(a, b) {
                        continue;
                    }
                    let (pra, prb) = (self.projectiles[a].priority, self.projectiles[b].priority);
                    let gt = self.game_time;
                    for (k, lost) in [(a, pra <= prb), (b, prb <= pra)] {
                        if !lost {
                            self.projectiles[k].priority -= 1;
                            continue;
                        }
                        let p = &mut self.projectiles[k];
                        let an = if p.cancel_anim >= 0 {
                            p.cancel_anim
                        } else {
                            p.rem_anim
                        };
                        Self::kill_proj(p, an);
                        let (owner, pid) = (p.owner, p.id);
                        if let Some(o) = self.idx(owner) {
                            self.fighters[o].proj_contacts.push(('x', pid, gt));
                        }
                    }
                }
            }
        }
        for pi in 0..self.projectiles.len() {
            if is_frozen(pi) {
                continue;
            }
            let p = &self.projectiles[pi];
            if p.dying || p.remove || p.miss_cd > 0 || self.beam_clash.is_some_and(|c| c.holds(p)) {
                continue;
            }
            let (p_owner, p_root, p_faction) = (p.owner, p.root, p.faction);
            c1.clear();
            Self::push_proj_boxes(p, 1, &mut c1);
            if c1.is_empty() {
                continue;
            }
            let Some(oi) = self.idx(p_owner).or_else(|| self.idx(p_root)) else {
                continue;
            };
            let juggle_key = self.juggle_source(oi);
            for d in 0..self.fighters.len() {
                let p = &self.projectiles[pi];
                if p.dying
                    || p.remove
                    || p.miss_cd > 0
                    || self.beam_clash.is_some_and(|c| c.holds(p))
                {
                    break;
                }
                if self.fighters[d].root == p_root {
                    continue;
                }
                if !self.can_be_hit(d, &p.hitdef, p_faction, juggle_key)
                    || self.ring_shot_misses(p, d)
                    || self.lane_shot_misses(p, d)
                {
                    continue;
                }
                self.fighters[d].fill_boxes(2, &mut c2);
                let Some(at) = Self::overlap(&c1, &c2) else {
                    continue;
                };
                let (hd, pid, pf) = (p.hitdef.clone(), p.id, p.facing);
                let (proj_x, proj_guard_dist) = (p.pos.x, p.guard_dist);
                self.apply_hit_from(oi, d, &hd, at, Some((pid, pf)), proj_x, proj_guard_dist);
                let gt = self.game_time;
                self.fighters[oi].proj_contacts.push(('c', pid, gt));
                let p = &mut self.projectiles[pi];
                p.hits -= 1;
                if p.hits <= 0 && p.remove_on_hit {
                    let a = p.hit_anim;
                    Self::kill_proj(p, a);
                } else {
                    p.miss_cd = p.miss_time.max(1);
                }
            }
        }
        self.scratch_c1 = c1;
        self.scratch_c2 = c2;
        self.projectiles.retain(|p| !p.remove);
    }

    pub fn is_mugen(&self, i: usize) -> bool {
        self.fighters[i].def.source == Source::Mugen
    }
}
