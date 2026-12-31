pub const LIT: &str = concat!(include_str!("view.wgsl"), include_str!("mesh.wgsl"));
pub const SHADOW: &str = include_str!("shadow.wgsl");
pub const FX: &str = concat!(include_str!("view.wgsl"), include_str!("fx.wgsl"));
pub const WORLD: &str = concat!(
    include_str!("view.wgsl"),
    include_str!("noise.wgsl"),
    include_str!("floor.wgsl"),
    include_str!("tide.wgsl")
);

#[cfg(test)]
mod tests {
    #[test]
    fn every_shader_parses_and_validates() {
        for (name, source) in [
            ("lit", super::LIT),
            ("shadow", super::SHADOW),
            ("fx", super::FX),
            ("world", super::WORLD),
        ] {
            let module = naga::front::wgsl::parse_str(source)
                .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(source)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(source)));
        }
    }
}
