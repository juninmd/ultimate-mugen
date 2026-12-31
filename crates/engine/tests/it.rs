#[cfg(fighters)]
mod abandoned_captive;
mod ai_stance;
#[cfg(fighters)]
mod ai_tactics;
#[cfg(fighters)]
mod air_dash;
mod air_hits;
mod air_interpolate;
mod air_recovery_landing;
mod angle_draw;
mod anim_elem_loop;
#[cfg(fighters)]
mod arena_crowd;
mod arena_duel;
mod arena_elixir;
mod arena_powers_fix;
mod arena_teams;
mod assert_special;
#[cfg(fighters)]
mod awakening_look;
#[cfg(fighters)]
mod beam_clash;
mod blast_landing;
mod bloom_form;
mod boss_arena_layout;
mod boss_bean;
mod boss_mode;
mod boss_phase;
#[cfg(fighters)]
mod boss_story;
mod boss_stun;
mod caldera_form;
mod camera_depth;
mod camera_zoom;
mod changeanim2_mirror_palette;
mod changeanim2_missing_anim;
mod changeanim2_victim_sprites;
mod char_coverage;
mod char_duel;
mod char_fuzz;
mod char_intro;
mod combat_logic;
mod combo_state;
mod control_handover;
mod coop;
mod court_form;
mod court_hall;
mod deck_form;
mod destroy_self;
mod diagnostics;
mod distance_localcoord;
mod edge_triggers;
mod enemy_selection;
mod escape_burst;
mod explod_layerno;
mod explods;
mod expr_edge;
mod final_boss;
mod form_defence;
mod form_preview;
#[cfg(fighters)]
mod form_wheel;
mod freeze_rules;
mod gethitvar;
#[cfg(fighters)]
mod goku_aimed_attacks;
#[cfg(fighters)]
mod goku_arena_powers;
#[cfg(fighters)]
mod goku_kamehamehas;
#[cfg(fighters)]
mod goku_ki_teleport;
#[cfg(fighters)]
mod goku_map_reach;
#[cfg(fighters)]
mod goku_new_moves;
#[cfg(fighters)]
mod goku_new_powers;
#[cfg(fighters)]
mod goku_silver_guardian;
#[cfg(fighters)]
mod goku_ssj4_genki;
#[cfg(fighters)]
mod goku_ssj4_teleport;
#[cfg(fighters)]
mod goku_ssj5_strength;
#[cfg(fighters)]
mod goku_swing_and_flight;
#[cfg(fighters)]
mod goku_ui_instinct;
mod grudge;
mod guard_dist;
#[cfg(fighters)]
mod guard_requires_input;
#[cfg(fighters)]
mod guard_threat;
#[cfg(fighters)]
mod guard_timing;
mod helper_body_doubles;
mod helper_identity_regressions;
mod helper_parity;
mod helper_round_rules;
mod helpers_binds;
mod hit_state_landing;
mod hitbox_clash;
mod hitdef_full;
mod hitdef_priority;
mod hitstun_gravity;
mod indexed_draw;
mod intro_leftover_ctrl;
mod introspection;
mod inverted_bounds;
mod juggle_ledger;
#[cfg(fighters)]
mod kaito_storm;
mod lane_brawler;
#[cfg(fighters)]
mod lane_depth;
#[cfg(fighters)]
mod lane_street;
mod life_systems;
mod linked_forms;
mod lint;
mod mirage_form;
mod modify_explod;
mod module_sctrls;
mod moonless_form;
#[cfg(fighters)]
mod move_requirements;
#[cfg(fighters)]
mod move_states;
mod mugen11_controllers;
mod mugen11_triggers;
mod mugen_awakening;
mod mugen_compat_regressions;
mod mugen_coverage_matrix;
mod mutators;
#[cfg(fighters)]
mod native_abilities_and_forms;
#[cfg(fighters)]
mod native_ability_blocks;
mod native_air_abilities;
#[cfg(fighters)]
mod native_air_normals;
#[cfg(fighters)]
mod native_attack_keyframes;
mod native_box_sprite_fit;
#[cfg(fighters)]
mod native_cinematics;
#[cfg(fighters)]
mod native_combo_routes;
#[cfg(fighters)]
mod native_energy_charge;
#[cfg(fighters)]
mod native_exotic_companions;
#[cfg(fighters)]
mod native_exotic_mechanics;
#[cfg(fighters)]
mod native_finisher;
mod native_hitbox_audit;
#[cfg(fighters)]
mod native_hold_release;
mod native_input_moves;
#[cfg(fighters)]
mod native_kits;
#[cfg(fighters)]
mod native_kits_extends;
#[cfg(fighters)]
mod native_life_requirements;
mod native_match_invariants;
mod native_no_stuck_states;
mod native_normal_reach;
mod native_power_normals;
#[cfg(fighters)]
mod native_quality_bar;
mod native_recovery_anims;
#[cfg(fighters)]
mod native_rolled_motions;
#[cfg(fighters)]
mod native_roster_lab;
#[cfg(fighters)]
mod native_same_button_chains;
#[cfg(fighters)]
mod native_signature_abilities;
#[cfg(fighters)]
mod native_supreme_architecture;
#[cfg(fighters)]
mod native_throw_and_armor;
#[cfg(fighters)]
mod native_traits;
mod native_ultimates;
mod oath;
mod object_shadows;
mod override_hit_vars;
mod own_intro_entry;
mod palette_layers;
mod palettes;
#[cfg(fighters)]
mod passive_time;
#[cfg(fighters)]
mod passives;
mod pause_background;
mod perfect_guard;
mod photo_camera;
#[cfg(fighters)]
mod pixel_states_test;
mod player_slot_triggers;
mod possession;
#[cfg(fighters)]
mod potential;
mod power_arena;
#[cfg(fighters)]
mod power_arena_opening;
mod power_arena_runaway;
mod projectile_teamside;
mod projectiles;
#[cfg(fighters)]
mod rekka;
mod replay_camera;
mod replay_roundtrip;
mod resized_script;
#[cfg(fighters)]
mod ring3d;
mod ring_out;
#[cfg(fighters)]
mod rivals;
#[cfg(fighters)]
mod roster;
#[cfg(fighters)]
mod round_ai_reset;
mod round_reset_and_stun;
#[cfg(fighters)]
mod round_spawn_reset;
#[cfg(fighters)]
mod rush_cancel;
#[cfg(fighters)]
mod rush_chase;
mod scene_triggers;
mod screen_bound;
mod script_physics;
mod scripted_air_landing;
#[cfg(fighters)]
mod signature;
mod skill_example_validation;
#[cfg(fighters)]
mod slot_macros;
mod source_characterization;
mod stage_bgctrl;
mod stage_blast_credit;
mod stage_camera;
#[cfg(fighters)]
mod stage_combat_smoke;
#[cfg(fighters)]
mod stage_dangers;
mod stage_interactivity;
#[cfg(fighters)]
mod stage_objects;
#[cfg(fighters)]
mod stage_objects_goal;
mod stage_player_sctrls;
mod stage_zones;
mod standing_hits;
mod stature;
mod storm_ai;
mod storm_form;
mod storm_scope;
#[cfg(fighters)]
mod story_npcs;
mod stress;
mod stress_resilience;
mod super_jump;
mod support;
mod swarm;
#[cfg(fighters)]
mod tag_team;
mod target_state_first_tick;
mod taunt;
mod team_camera_pilot;
mod team_mode_trigger;
mod team_no_dramatic_pause;
mod team_noko;
mod team_slot_triggers;
mod team_spawn;
mod throne_form;
mod tick_alloc;
mod time_over;
mod toll_form;
mod training_mode;
#[cfg(fighters)]
mod umf_conversion_features;
mod umf_only_tweaks;
#[cfg(fighters)]
mod wall_bounce;
mod wall_shatter;
mod whiteout_form;
#[cfg(fighters)]
mod wiki_examples;
mod wiki_sync;

#[test]
fn every_test_file_is_registered_in_it_rs() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let registered = include_str!("it.rs");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let stem = path.file_stem().unwrap().to_str().unwrap();
            assert!(
                stem == "it" || registered.contains(&format!("mod {stem};")),
                "tests/{stem}.rs is not compiled: add `mod {stem};` to tests/it.rs"
            );
        }
    }
}
mod mugen_param_wiring;
