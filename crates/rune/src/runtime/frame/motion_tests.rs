use crate::native_surface::{ByteFrame, ColorInfo, Format, NativeSurface, SurfaceFit};
use crate::{Cx, El, Env, Runtime, el};

fn view(surface: &Option<NativeSurface>, _: &mut Cx<Option<NativeSurface>>) -> El {
    let video = el().size(64.0, 48.0);
    let video = match surface {
        Some(surface) => video.native_surface(surface, SurfaceFit::Fill),
        None => video,
    };
    el().child(video)
}

fn runtime(with_surface: bool) -> Runtime<Option<NativeSurface>> {
    let surface = NativeSurface::new();
    surface.push_bytes(ByteFrame { width: 1, height: 1, format: Format::Bgra, color: ColorInfo::default(),
        planes: [vec![255; 4], vec![]] }, 1).unwrap();
    let mut rt = Runtime::new(with_surface.then_some(surface), view, (64.0, 48.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

#[test]
fn a_shown_native_surface_counts_as_motion() {
    assert!(runtime(true).loops_shown());
}

#[test]
fn a_still_window_has_no_motion() {
    assert!(!runtime(false).loops_shown());
}
