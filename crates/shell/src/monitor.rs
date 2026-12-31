use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;

const ROOM_FOR_FRAME: f32 = 0.9;

pub fn fit(want: [u32; 2], monitor: [u32; 2]) -> [u32; 2] {
    let unknown = monitor.contains(&0) || want.contains(&0);
    if unknown || (want[0] <= monitor[0] && want[1] <= monitor[1]) {
        return want;
    }
    let ratio = |i: usize| monitor[i] as f32 * ROOM_FOR_FRAME / want[i] as f32;
    let k = ratio(0).min(ratio(1));
    want.map(|side| ((side as f32 * k).round() as u32).max(1))
}

pub(crate) fn fitted(monitor: Option<MonitorHandle>, want: [u32; 2]) -> PhysicalSize<u32> {
    let room = monitor.map_or([0, 0], |m| m.size().into());
    let [w, h] = fit(want, room);
    PhysicalSize::new(w, h)
}

pub(crate) fn opening(event_loop: &ActiveEventLoop, cfg: &crate::Config) -> PhysicalSize<u32> {
    if cfg.exact_size {
        return PhysicalSize::new(cfg.width, cfg.height);
    }
    let monitor = event_loop
        .primary_monitor()
        .or_else(|| event_loop.available_monitors().next());
    fitted(monitor, [cfg.width, cfg.height])
}

#[cfg(test)]
mod tests {
    use super::fit;

    const FULL_HD: [u32; 2] = [1920, 1080];

    #[test]
    fn the_first_run_fits_an_old_monitor_and_keeps_the_picture_shape() {
        for monitor in [
            [640, 480],
            [800, 600],
            [1024, 768],
            [1280, 1024],
            [1366, 768],
            [1080, 1920],
        ] {
            let [w, h] = fit(FULL_HD, monitor);
            assert!(w < monitor[0] && h < monitor[1], "{monitor:?} got {w}x{h}");
            assert!(
                (w as f32 / h as f32 - 16.0 / 9.0).abs() < 0.01,
                "{monitor:?} got {w}x{h}"
            );
        }
    }

    #[test]
    fn a_window_that_fits_is_left_alone() {
        for monitor in [FULL_HD, [2560, 1080], [5120, 1440], [0, 0]] {
            assert_eq!(fit(FULL_HD, monitor), FULL_HD);
        }
    }
}
