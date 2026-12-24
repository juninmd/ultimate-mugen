pub fn wrap(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

pub fn heading(angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    [s, c]
}

pub fn approach(from: f32, to: f32, most: f32) -> f32 {
    let delta = wrap(to - from);
    wrap(from + delta.clamp(-most, most))
}
