pub enum Screen {
    Title,
    Menu {
        cur: usize,
    },
    StoryCheckpoint {
        checkpoint: crate::story::checkpoint::Checkpoint,
        hero: usize,
        cur: u8,
    },
    StoryCodex {
        checkpoint: crate::story::checkpoint::Checkpoint,
        hero: usize,
        cur: usize,
    },
    Select {
        cur: [usize; 2],
        picking: usize,
        picked: [Option<usize>; 2],
    },
    Stages {
        cur: usize,
    },
    Vs {
        t: f32,
        step: u8,
    },
    Fight,
    Results {
        winner: usize,
        cur: usize,
    },
    Story {
        t: f32,
    },
    Tower {
        t: f32,
    },
    Tournament {
        t: f32,
    },
    BossRush {
        t: f32,
    },
    League {
        t: f32,
    },
    /// Power Arena setup: squad size, enemy count and kind
    ArenaSetup {
        row: usize,
    },
    /// Survival game over: final score and fights won
    SurvivalOver {
        score: i64,
        rounds: usize,
        cur: usize,
        new_record: bool,
    },
    Controls,
    CharTuning {
        ch: usize,
        cur: usize,
    },
    StoryStudio {
        cur: usize,
    },
    EpilogueStudio {
        cur: usize,
    },
    Mugen {
        view: u8,
        page: usize,
    },
    Market,
    Online {
        pick: usize,
        ready: bool,
        row: usize,
    },
    /// on-disk replay browser
    Replays {
        cur: usize,
    },
    /// local player card; tab 0 card, 1 fighters, 2 matches, 3 rivals, 4 achievements
    PlayerCard {
        tab: usize,
    },
    Settings {
        tab: usize,
        cur: usize,
        from_fight: bool,
    },
    /// story scene: 0 arcade opening · 1 before the boss · 2 ending
    Cutscene {
        kind: u8,
        page: usize,
        t: f32,
    },
}
