use super::effects::{art_res, FrameArt};
use super::recolor::Recolor;
use super::types::{NativeChar, NativeFrame};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const SPRITE_ROOT: &str = "assets/chars/sprites";
pub(super) const BASE_STEM: &str = "01_idle";
const STAND_HURT: [f32; 4] = [-22.0, -96.0, 22.0, 0.0];
const CROUCH_HURT: [f32; 4] = [-24.0, -64.0, 24.0, 0.0];
const LYING_HURT: [f32; 4] = [-46.0, -26.0, 46.0, 0.0];
pub(super) const STRIKE_BOX: [f32; 4] = [2.0, -84.0, 38.0, -32.0];
pub(super) const STAND_UNITS: f32 = 100.0;

pub(super) fn try_load(
    nc: &NativeChar,
    fr: &NativeFrame,
    palette: Option<&Value>,
) -> Option<FrameArt> {
    load_art(nc, fr, palette, true)
}

pub(super) fn load_art(
    nc: &NativeChar,
    fr: &NativeFrame,
    palette: Option<&Value>,
    fit: bool,
) -> Option<FrameArt> {
    if fr.effect.is_some() {
        return None;
    }
    let recolor = palette.and_then(|p| Recolor::new(nc.art.style.get("colors"), p));
    let (mut render, _) = load_pose_with_source(
        &sprite_roots(nc.sprite_dir()),
        &native_frame_sprite_key(fr),
        fr.hit.is_some(),
        recolor.as_ref(),
        fit,
    )?;
    let height_ratio = nc
        .stats
        .height
        .filter(|height| height.is_finite() && *height > 0.0)
        .unwrap_or(STAND_UNITS as f64) as f32
        / STAND_UNITS;
    render.scale *= height_ratio;
    if fit {
        super::pixel_hit::fit_to_character(nc, fr, &mut render, height_ratio);
        if !super::mugen_parity::exact_boxes(nc) {
            super::pixel_fit::fit_boxes(&mut render, fr);
        }
    }
    Some(render)
}

pub fn native_frame_sprite_key(fr: &NativeFrame) -> String {
    match (&fr.sprite, &fr.pose) {
        (Some(s), _) => s.clone(),
        (None, Some(Value::String(p))) => p.clone(),
        (None, Some(pose)) => {
            let bytes = serde_json::to_vec(pose).unwrap_or_default();
            let digest = bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
                (hash ^ *byte as u64).wrapping_mul(0x100000001b3)
            });
            format!("inline_{digest:016x}")
        }
        _ => "idle".to_string(),
    }
}

pub(super) fn sprite_roots(id: &str) -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from(SPRITE_ROOT).join(id),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(SPRITE_ROOT)
            .join(id),
    ];
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        roots.push(dir.join(SPRITE_ROOT).join(id));
    }
    roots
}

fn load_pose_with_source(
    roots: &[PathBuf],
    pose: &str,
    striking: bool,
    recolor: Option<&Recolor>,
    fit: bool,
) -> Option<(FrameArt, PathBuf)> {
    let lower = pose.to_ascii_lowercase();
    let stem = pose_stem(&lower);
    super::variant_art::candidates(roots, pose, stem).find_map(|(root, name)| {
        read_render(root, name, &lower, stem, striking, recolor, fit)
            .map(|render| (render, root.join(format!("{name}.png"))))
    })
}

pub fn audit_native_sprite_frames(character: &NativeChar) -> Value {
    let character = &super::compile::with_defaults(character);
    use std::hash::{Hash, Hasher};
    let roots = sprite_roots(character.sprite_dir());
    let animations: Vec<Value> = character.anims.iter().map(|(animation, data)| {
        let frames: Vec<Value> = data.frames.iter().enumerate().map(|(index, frame)| {
            let pose = native_frame_sprite_key(frame);
            if frame.effect.is_some() {
                return serde_json::json!({"frame": index, "pose": pose, "resolution": "procedural-effect"});
            }
            match load_pose_with_source(&roots, &pose, frame.hit.is_some(), None, true) {
                Some((render, source)) => {
                    let stem = source.file_stem().and_then(|name| name.to_str()).unwrap_or_default();
                    let lower = pose.to_ascii_lowercase();
                    let resolution = if stem == pose { "exact" } else if stem == BASE_STEM && !lower.starts_with("idle") { "idle-reuse" } else if stem == pose_stem(&lower) { "shared-pose" } else { "fallback-idle" };
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    if let Some(image) = render.image { image.w.hash(&mut hasher); image.h.hash(&mut hasher); image.rgba().hash(&mut hasher); }
                    serde_json::json!({"frame": index, "pose": pose, "resolution": resolution, "file": source, "pixelFingerprint": format!("{:016x}", hasher.finish())})
                }
                None => serde_json::json!({"frame": index, "pose": pose, "resolution": "missing"}),
            }
        }).collect();
        let unique: std::collections::HashSet<&str> = frames.iter().filter_map(|frame| frame.get("pixelFingerprint").and_then(Value::as_str)).collect();
        serde_json::json!({"animation": animation, "uniqueBodyImages": unique.len(), "frames": frames})
    }).collect();
    serde_json::json!({"id": character.id, "declaredHeight": character.stats.height, "avatar": roots.iter().any(|root| root.join("portrait.png").is_file()), "animations": animations})
}

fn read_render(
    root: &Path,
    name: &str,
    lower: &str,
    stem: &str,
    striking: bool,
    recolor: Option<&Recolor>,
    fit: bool,
) -> Option<FrameArt> {
    let (dec, meta) = super::variant_art::open(root, name)?;
    let mut rgba = dec.rgba.clone();
    let res = art_res().max(0.1);
    let frame = meta
        .get("frames")
        .and_then(|frames| frames.get(name))
        .unwrap_or(&Value::Null);
    let hair_region = super::variant_art::hair_region(frame);
    if let Some(recolor) = recolor.filter(|_| fit) {
        recolor.apply_in_region(
            Arc::make_mut(&mut rgba).as_mut_slice(),
            dec.width,
            hair_region,
        );
    }
    let positive = |value: Option<&Value>| {
        value
            .and_then(Value::as_f64)
            .filter(|number| number.is_finite() && *number > 0.0 && *number <= f32::MAX as f64)
            .map(|number| number as f32)
    };
    let units = positive(frame.get("refHeight"))
        .or_else(|| positive(meta.get("refHeight")))
        .unwrap_or(dec.height as f32)
        .max(1.0);
    let axis = |key: &str, default: f32, limit: f32| {
        frame
            .get(key)
            .and_then(Value::as_f64)
            .filter(|number| number.is_finite() && *number >= 0.0 && *number <= limit as f64)
            .map_or(default, |number| number as f32)
    };
    let axis_x = axis("axisX", dec.width as f32 / 2.0, dec.width as f32);
    let axis_y = axis("axisY", dec.height as f32, dec.height as f32);
    let hurt = fit.then(|| {
        super::pixel_hurt::fit_body(
            hurtbox(lower, stem),
            stem,
            &rgba,
            dec.width,
            dec.height,
            [axis_x, axis_y],
            STAND_UNITS / units,
        )
    });
    let c = super::pixel_crop::crop_art(
        dec.width,
        dec.height,
        rgba,
        dec.bounds,
        recolor.filter(|_| !fit),
        hair_region,
    );
    Some(FrameArt {
        width: c.image.w as f32 * res,
        height: c.image.h as f32 * res,
        axis_x: (axis_x - c.left) * res,
        axis_y: (axis_y - c.top) * res,
        image: Some(c.image),
        scale: STAND_UNITS / units / res,
        hurt: hurt.into_iter().collect(),
        hit: if striking { vec![STRIKE_BOX] } else { vec![] },
    })
}

pub(super) fn hurtbox(lower: &str, stem: &str) -> [f32; 4] {
    if stem == "14_lie" {
        LYING_HURT
    } else if lower.contains("crouch") {
        CROUCH_HURT
    } else {
        STAND_HURT
    }
}

pub(super) fn pose_stem(p: &str) -> &'static str {
    match p {
        "idle1" | "idle3" => "07_idle1",
        "idle2" => "08_idle2",
        "hith1" => "09_hit1",
        "hith2" => "10_hit2",
        "hith3" => "11_hit3",
        "hitair1" | "fall1" | "trip" => "12_fall1",
        "hitair2" | "fall2" | "bounce" => "13_fall2",
        "lie" | "dead" | "lose" => "14_lie",
        "powerup0" => "15_power0",
        "powerup1" => "16_power1",
        "powerup2" => "17_power2",
        _ if p.starts_with("df") => "14_lie",
        _ => basic_stem(p),
    }
}

fn basic_stem(p: &str) -> &'static str {
    let has = |keys: &[&str]| keys.iter().any(|k| p.contains(k));
    if has(&[
        "idle", "walk", "run", "stand", "turn", "crouch", "land", "hop", "guard", "getup",
        "recover",
    ]) {
        BASE_STEM
    } else if has(&["jab", "punch"]) || p.starts_with("str") {
        "02_attack1"
    } else if has(&["kick", "lk", "hk", "sweep"]) {
        "03_attack2"
    } else if has(&["special", "super", "arc", "frost", "cut", "rise"]) || p.starts_with("sp") {
        "04_special"
    } else if has(&["proj", "blast", "fireball", "wave", "gale"]) {
        "05_projectile"
    } else if has(&["win", "vic", "taunt", "intro"]) {
        "06_victory"
    } else {
        BASE_STEM
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiny_skia::Pixmap;

    fn load_pose(
        roots: &[PathBuf],
        pose: &str,
        striking: bool,
        recolor: Option<&Recolor>,
    ) -> Option<FrameArt> {
        load_pose_with_source(roots, pose, striking, recolor, true).map(|(render, _)| render)
    }

    fn write_png(dir: &Path, name: &str, w: u32, h: u32) {
        let mut pm = Pixmap::new(w, h).unwrap();
        pm.fill(tiny_skia::Color::from_rgba8(200, 20, 20, 255));
        pm.save_png(dir.join(format!("{name}.png"))).unwrap();
    }

    fn fixture(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ume-pixel-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn frame_geometry_overrides_preserve_floor_anchor_and_body_scale() {
        let dir = fixture("frame-geometry");
        write_png(&dir, "walk0", 400, 600);
        std::fs::write(
            dir.join("meta.json"),
            r#"{"refHeight":200,"frames":{"walk0":{"refHeight":400,"axisX":180,"axisY":560}}}"#,
        )
        .unwrap();
        let render = load_pose(std::slice::from_ref(&dir), "walk0", false, None).unwrap();
        assert!((render.axis_y * render.scale - 140.0).abs() < 0.001);
        assert!((render.axis_x * render.scale - 45.0).abs() < 0.001);
        assert!((400.0 * art_res() * render.scale - 100.0).abs() < 0.001);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(fighters)]
    #[test]
    fn declared_height_scales_body_and_hurtboxes_together() {
        let mut fighter: NativeChar =
            serde_json::from_str(include_str!("../../../assets/chars/bruno.json")).unwrap();
        let frame: NativeFrame =
            serde_json::from_value(serde_json::json!({"pose": "idle0", "ticks": 1})).unwrap();
        fighter.stats.height = Some(100.0);
        let baseline = try_load(&fighter, &frame, None).unwrap();
        fighter.stats.height = Some(116.0);
        let taller = try_load(&fighter, &frame, None).unwrap();
        assert!((taller.scale / baseline.scale - 1.16).abs() < 0.001);
        assert!((taller.hurt[0][1] / baseline.hurt[0][1] - 1.16).abs() < 0.03);
        fighter.stats.height = Some(f64::NAN);
        assert_eq!(
            try_load(&fighter, &frame, None).unwrap().scale,
            baseline.scale
        );
    }

    #[cfg(fighters)]
    #[test]
    fn effect_frames_do_not_fall_back_to_fighter_idle() {
        let fighter: NativeChar =
            serde_json::from_str(include_str!("../../../assets/chars/bruno.json")).unwrap();
        let frame: NativeFrame =
            serde_json::from_value(serde_json::json!({"effect": {"kind": "orb"}, "ticks": 1}))
                .unwrap();
        assert!(try_load(&fighter, &frame, None).is_none());
    }

    #[test]
    fn every_standard_state_pose_has_its_own_stem() {
        let expected = [
            ("idle0", "01_idle"),
            ("idle1", "07_idle1"),
            ("idle2", "08_idle2"),
            ("idle3", "07_idle1"),
            ("hith1", "09_hit1"),
            ("hith2", "10_hit2"),
            ("hith3", "11_hit3"),
            ("hitair1", "12_fall1"),
            ("fall1", "12_fall1"),
            ("trip", "12_fall1"),
            ("hitair2", "13_fall2"),
            ("fall2", "13_fall2"),
            ("bounce", "13_fall2"),
            ("lie", "14_lie"),
            ("dead", "14_lie"),
            ("lose", "14_lie"),
            ("dflie", "14_lie"),
            ("dfprop2", "14_lie"),
            ("dfreach1", "14_lie"),
            ("powerup0", "15_power0"),
            ("powerup1", "16_power1"),
            ("powerup2", "17_power2"),
        ];
        for (pose, stem) in expected {
            assert_eq!(pose_stem(pose), stem, "{pose}");
        }
    }

    #[test]
    fn attack_poses_keep_their_base_stems() {
        assert_eq!(pose_stem("jab1"), "02_attack1");
        assert_eq!(pose_stem("lkick0"), "03_attack2");
        assert_eq!(pose_stem("rise2"), "04_special");
        assert_eq!(pose_stem("blast1"), "05_projectile");
        assert_eq!(pose_stem("win0"), "06_victory");
        assert_eq!(
            pose_stem("white"),
            "01_idle",
            "a pose merely containing 'hit' is not a damage pose"
        );
    }

    #[test]
    fn exact_file_wins_then_stem_then_idle() {
        let dir = fixture("order");
        write_png(&dir, "01_idle", 10, 20);
        write_png(&dir, "09_hit1", 30, 20);
        write_png(&dir, "jab0", 50, 20);
        let roots = [dir.clone()];
        let art_width = |pose: &str| {
            load_pose(&roots, pose, false, None)
                .unwrap()
                .image
                .unwrap()
                .w
        };
        assert_eq!(art_width("jab0"), 50);
        assert_eq!(art_width("hitH1"), 30);
        assert_eq!(
            art_width("hitH3"),
            10,
            "no hit3 art: falls back to the base pose"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reference_height_keeps_every_pose_at_one_scale() {
        let dir = fixture("scale");
        write_png(&dir, "01_idle", 40, 200);
        write_png(&dir, "14_lie", 200, 200);
        std::fs::write(dir.join("meta.json"), r#"{"refHeight": 160}"#).unwrap();
        let roots = [dir.clone()];
        let stand = load_pose(&roots, "idle0", false, None).unwrap();
        let lying = load_pose(&roots, "lie", false, None).unwrap();
        assert_eq!(stand.scale, lying.scale);
        assert!(
            (stand.scale * 160.0 - STAND_UNITS / art_res()).abs() < 1e-3,
            "standing body is {STAND_UNITS} units tall"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn lying_body_gets_a_low_wide_hurtbox() {
        let dir = fixture("hurt");
        write_png(&dir, "01_idle", 10, 10);
        write_png(&dir, "14_lie", 10, 10);
        let roots = [dir.clone()];
        assert_ne!(
            load_pose(&roots, "lie", false, None).unwrap().hurt,
            vec![STAND_HURT]
        );
        assert_eq!(
            load_pose(&roots, "idle0", false, None).unwrap().hurt,
            vec![STAND_HURT]
        );
        assert_eq!(
            load_pose(&roots, "crouch1", false, None).unwrap().hurt,
            vec![CROUCH_HURT]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_art_returns_none_so_the_rig_takes_over() {
        let dir = fixture("none");
        assert!(load_pose(std::slice::from_ref(&dir), "idle0", false, None).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
