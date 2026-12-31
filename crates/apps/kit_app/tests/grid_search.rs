//! That the places of a world are searched the same with the collision's grid as without, and how much
//! sooner. `KIT_COST_WORLD` is the world, `KIT_COST_AT` its places, with commas between. By hand:
//! `cargo test --release -p kit_app --test grid_search -- --ignored --nocapture`.
//! (How long a picture takes there: `python workshop/craft/speed.py WORLD`.)

use std::path::PathBuf;
use std::time::Instant;

use kit_app::session::{Session, Start};

/// In `KIT_COST_AT`'s places: thousands of searches for floors, walls and ceilings where there are some,
/// with the grid (`eng_collision`) and without, which have to find the same.
#[test]
#[ignore = "by hand"]
fn a_place_is_searched_as_without_the_grid() {
    use eng_collision::bgcheck::{CHECK_ALL, IGNORE_ENTITY};
    use glam::Vec3;
    const SEARCHES: usize = 3000;
    let folder = PathBuf::from(std::env::var_os("KIT_COST_WORLD").expect("KIT_COST_WORLD"));
    let mut n = 4711u32;
    let mut chance = move || {
        n = n.wrapping_mul(1664525).wrapping_add(1013904223);
        (n >> 8) as f32 / (1 << 24) as f32
    };
    for start in std::env::var("KIT_COST_AT").expect("KIT_COST_AT").split(',') {
        let place = start.split('/').next().unwrap();
        let s = Session::new(Start { folder: folder.clone(), place: Some(place.into()), saves: Some(std::env::temp_dir().join("kit_place_cost")), ..Default::default() }).unwrap();
        let t = Instant::now();
        let quick = eng_collision::bgcheck::CollisionContext::new(s.play.col.header.clone());
        let made = t.elapsed();
        let mut slow = quick.clone();
        slow.one_by_one();
        let polys = &quick.header.polys;
        let asked: Vec<(Vec3, Vec3, f32)> = (0..SEARCHES)
            .map(|i| {
                let p = &polys[((chance() * polys.len() as f32) as usize).min(polys.len() - 1)];
                let mut off = |by: f32| Vec3::new(chance() - 0.5, chance() - 0.4, chance() - 0.5) * by;
                let a = quick.header.vertex(p.a()) + off(120.0);
                (a, a + off(if i % 4 == 0 { 3000.0 } else { 80.0 }), [14.0, 18.0, 40.0, 90.0][i % 4])
            })
            .collect();
        let find = |c: &eng_collision::bgcheck::CollisionContext| {
            let t = Instant::now();
            let found: Vec<_> = asked
                .iter()
                .map(|&(a, b, r)| (c.entity_raycast_down(a), c.check_line(IGNORE_ENTITY, 0, a, b, 1.0, CHECK_ALL), c.check_wall(IGNORE_ENTITY, b, a, r, 26.0, 0), c.check_ceiling(IGNORE_ENTITY, a, 60.0), c.sph_vs_first_poly(a, r)))
                .collect();
            (found, t.elapsed().as_secs_f64() * 1e6 / asked.len() as f64)
        };
        let ((q, fast), (o, one)) = (find(&quick), find(&slow));
        let differ = q.iter().zip(&o).filter(|(a, b)| a != b).count();
        println!("{place}: {} surfaces, made in {:.0} ms; five searches take {fast:.1} us, one by one {one:.0} us; {differ} of {SEARCHES} differ", polys.len(), made.as_secs_f64() * 1000.0);
        assert_eq!(differ, 0);
    }
}
