//! A creature of a world's own is posed on the card, and flames are drawn many at once: both have to
//! look as they do posed here and drawn one by one. Skips without a GPU.

use std::f32::consts::PI;

use eng_gfx::combiner::{Combiner, encode};
use eng_gfx::{Batch, BlendMode, CullMode, DrawCmd, DrawList, DrawLists, DrawParams, G_AFAR, G_GIVES_WAY, G_PAINTED, Material, MeshKey, NO_BONE, SegmentValues, Vertex};
use eng_render::{Camera, Lighting, MeshCache, MeshSource, Renderer, Target};
use glam::{Mat4, Vec2, Vec3};

const SEG: u8 = 0x0E;
const SIZE: (u32, u32) = (96, 72);

struct One(DrawList);

impl MeshSource for One {
    fn mesh(&mut self, _: &MeshKey) -> Option<DrawList> {
        Some(self.0.clone())
    }
}

/// Three triangles, with the first bone, the second and none; the primitive colour is the draw's own.
fn mesh(geometry_mode: u32) -> DrawList {
    let material = Material {
        // (PRIMITIVE - 0) * SHADE + 0
        combiner: Combiner::decode(encode([3, 15, 4, 7, 3, 7, 4, 7], [3, 15, 4, 7, 3, 7, 4, 7])),
        two_cycle: false,
        prim: [255; 4],
        prim_lod_frac: 0,
        lod_frac: 0,
        env: [255; 4],
        fog: [0; 4],
        blend_color: [0; 4],
        geometry_mode,
        othermode_h: 0,
        othermode_l: 0,
        textures: [None, None],
        blend: BlendMode::Translucent,
        cull: CullMode::None,
        depth_test: true,
        depth_write: false,
        decal: false,
        lit: false,
        texgen: false,
        bilinear: false,
        uv_dyn: [None, None],
        env_dyn: None,
        prim_dyn: Some(SEG),
        fog_blend: false,
    };
    let v = |bone, x, y, color| Vertex { bone, pos: Vec3::new(x, y, 0.0), normal: Vec3::Z, color, uv: [Vec2::ZERO; 2] };
    let vertices = [0, 1, NO_BONE].into_iter().flat_map(|b| [v(b, -10.0, 0.0, [255, 80, 0, 255]), v(b, 10.0, 0.0, [0, 255, 80, 255]), v(b, 0.0, 20.0, [80, 0, 255, 255])]).collect();
    let mut d = DrawList::default();
    d.batches.push(Batch { material: 0, vertices, sources: Vec::new() });
    d.materials.push(material);
    d
}

/// The picture of `frames`, one after another with the same renderer: the last one's.
fn picture(gpu: &(wgpu::Device, wgpu::Queue), mesh: DrawList, frames: &[Vec<DrawCmd>]) -> Vec<u8> {
    let (device, queue) = gpu;
    let (mut r, mut cache, mut source) = (Renderer::new(device, queue), MeshCache::new(), One(mesh));
    let t = Target::new(device, SIZE.0, SIZE.1);
    let cam = Camera { target: Vec3::ZERO, yaw: 0.0, pitch: 0.0, distance: 100.0, fov_y: PI / 3.0, clip: Some((10.0, 1000.0)), up: Vec3::Y };
    for xlu in frames {
        let lists = DrawLists { xlu: xlu.clone(), ..Default::default() };
        let mut enc = device.create_command_encoder(&Default::default());
        r.render_lists(device, queue, &mut enc, &t, &lists, &mut cache, &mut source, &cam, &Lighting::default(), &[], [0.0, 0.0, 0.0, 1.0]);
        queue.submit([enc.finish()]);
    }
    t.read_rgba(device, queue).unwrap()
}

/// What the game's window has here and what else there is: their shader compilers differ.
fn gpus() -> Vec<(wgpu::Device, wgpu::Queue)> {
    [wgpu::Backends::DX12, wgpu::Backends::VULKAN, wgpu::Backends::METAL].into_iter().filter_map(|b| eng_render::headless_on(b).ok()).collect()
}

fn assert_same(a: &[u8], b: &[u8]) {
    assert!(a.chunks(4).filter(|p| p[..3] != [0; 3]).count() > 300, "something's drawn");
    let most = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
    assert!(most <= 2, "{most}");
}

fn at(x: f32, turn: f32) -> Mat4 {
    Mat4::from_translation(Vec3::new(x, -8.0, 0.0)) * Mat4::from_rotation_z(turn)
}

fn cmd(transform: Mat4, bones: Vec<Mat4>, prim: [u8; 4], together: bool) -> DrawCmd {
    let mut v = SegmentValues::default();
    v.prim[SEG as usize] = Some(prim);
    DrawCmd { mesh: MeshKey::named("it"), transform, bones, params: DrawParams { segments: Some(v), together, ..Default::default() } }
}

#[test]
fn a_creature_posed_on_the_card_stands_as_one_posed_here() {
    for gpu in gpus() {
        // Two of them, in two poses, the second frame's not the first's.
        let frame = |t: f32| {
            let pose = |k: f32| vec![at(-6.0 * k, t), Mat4::from_scale(Vec3::splat(0.6)) * at(9.0, -t * k)];
            vec![cmd(at(-22.0, 0.2), pose(1.0), [255, 255, 255, 200], false), cmd(at(20.0, -t), pose(2.0), [255, 200, 90, 160], false)]
        };
        let frames = [frame(0.3), frame(0.9)];
        assert_same(&picture(&gpu, mesh(0), &frames), &picture(&gpu, mesh(G_PAINTED), &frames));
    }
}

#[test]
fn many_drawn_together_look_as_one_after_another() {
    for gpu in gpus() {
        // Seen through, one over the other: their order counts. More of them in the second frame.
        let frame = |n: u32, together| (0..n).map(|i| cmd(at(i as f32 * 5.0 - 30.0, i as f32 * 0.3), Vec::new(), [255 - i as u8 * 15, 60 + i as u8 * 15, 128, 150], together)).collect();
        let frames = |together| [frame(2, together), frame(12, together)];
        // a world's own, with pictures for afar, as well
        for mode in [0, G_AFAR] {
            assert_same(&picture(&gpu, mesh(mode), &frames(false)), &picture(&gpu, mesh(mode), &frames(true)));
        }
    }
}

#[test]
fn one_that_gives_way_and_one_that_comes_make_a_whole_one() {
    for gpu in gpus() {
        // as a place's trees are
        let mut solid = mesh(G_GIVES_WAY | G_AFAR);
        (solid.materials[0].blend, solid.materials[0].depth_write) = (BlendMode::Opaque, true);
        let of = |there: &[u8]| picture(&gpu, solid.clone(), &[there.iter().map(|n| cmd(at(0.0, 0.3) * Mat4::from_scale(Vec3::splat(3.0)), Vec::new(), [255, 200, 90, *n], true)).collect()]);
        let light = |p: &[u8]| p.chunks(4).map(|p| p[..3].iter().map(|c| *c as f32).sum::<f32>()).sum::<f32>();
        let whole = of(&[255]);
        for n in [0, 20, 63, 101, 126] {
            assert_same(&of(&[n, 128 + n]), &whole);
            // and as much of the one that comes is there as should be
            assert!((light(&of(&[128 + n])) / light(&whole) - n as f32 / 126.0).abs() < 0.05, "{n}");
        }
    }
}
