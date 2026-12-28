"""python workshop/textures/write.py: a hundred repeating textures into out/workshop/textures, sheets to look at, and the checks."""
from scene import *
import shutil
ORIG = os.path.join(HERE, '..', '..', 'out', 'overworld', 'textures')
BESIDE = [('brick_olive', 'brick_olive_b', 'forest_temple/fot_brick'), ('block_wall_mossy', 'brick_mossy_grey_b', 'forest_temple/fot_mossy_brick'), ('grass_soft', 'grass_fine_b', 'forest_temple/fot_grass'), ('dirt', 'dirt_b', 'hyrule_field/hf_dirt'),
 ('planks_brown', 'planks_b', 'lon_lon_buildings/llb_floor_wood'), ('bark', 'bark_b', 'deku_tree/dt_mat12'), ('cliff_grass_top', 'cliff_streaked_b', 'hyrule_castle/hc_cliff'), ('lava_crust', 'lava_dark_b', 'dodongos_cavern/dcv_lava_crust'), ('vine_hanging', 'vine_leafy_b', 'forest_temple/fot_mat16')]
def variations():
    from first import masonry, boards, cliff, OLIVE, GREY, OCHRE, RUST, BLUE, BROWN
    r = []
    for n, p in (('olive', OLIVE), ('grey', GREY), ('ochre', OCHRE), ('rust', RUST), ('blue', BLUE), ('brown', BROWN)):
        t = T(32, 32, 40 + len(r)); r.append((f'brick_{n}', t.out(masonry(t, *t.bricks(4, 2, jx=.15, jy=.1), p)[0]), False))
        t = T(32, 64, 40 + len(r)); r.append((f'cliff_{n}', t.out(cliff(t, p, p)), False))
        t = T(32, 32, 40 + len(r)); r.append((f'planks_{n}', t.out(boards(t, 3, p, knots=2)[0]), False))
    return sorted(r, key=lambda q: q[0].split('_')[0])
if __name__ == '__main__':
    r = build(['first', 'second', 'third', 'fourth']); g = {n: im for _, n, im, *_ in r}; look = os.path.join(OUT, '_look'); os.makedirs(look, exist_ok=True); bad = []
    for cat, n, im, e, w, h in r:
        os.makedirs(os.path.join(OUT, cat), exist_ok=True); im.save(os.path.join(OUT, cat, n + '.png'))
        a = np.asarray(im).astype(int); k = len(np.unique(a[..., :3].reshape(-1, 3), axis=0))
        if im.size != (w, h) or max(w, h) > 64 or (w * h > 2048 and k > 16) or not set(np.unique(a[..., 3])) <= {0, 255} or ((a[..., :3] >> 3 << 3 | a[..., :3] >> 5) != a[..., :3]).any(): bad.append((n, 'limits', k))
        if a[..., 3].min() == 255:         # is the step over the edge larger than the steps inside?
            for ax in (0, 1):
                d = np.abs(np.diff(np.concatenate([a, a.take([0], ax)], ax), axis=ax))[..., :3].mean((1 - ax, 2)); 
                if d[-1] > np.sort(d[:-1])[-1] * 1.25: bad.append((n, 'seam', 'across' if ax else 'up', round(d[-1] / d[:-1].max(), 2)))
    cats = sorted({x[0] for x in r})
    for c in cats: show([(n, im, e) for cat, n, im, e, *_ in r if cat == c], os.path.join(look, c + '.png'), cols=5)
    os.makedirs(os.path.join(OUT, 'variations'), exist_ok=True); v = variations(); [im.save(os.path.join(OUT, 'variations', n + '.png')) for n, im, _ in v]; show(v, os.path.join(look, 'variations.png'), cols=6)
    q = scenes(g); sh = Image.new('RGB', (3 * 648, (len(q) + 2) // 3 * 488), (40, 40, 60))
    for i, (n, im) in enumerate(q): sh.paste(im.resize((640, 480), Image.BICUBIC), (i % 3 * 648, i // 3 * 488))
    sh.save(os.path.join(look, 'rooms.png')); b = []
    import glob
    for m, n, o in BESIDE:
        f = os.path.join(ORIG, o + '.png'); e = 'vine' in m
        b += [('A ' + m, g[m], e), ('B ' + n, g[n], e), ('ORIGINAL ' + os.path.basename(o), Image.open(f).convert('RGBA'), e)]
    show(b, os.path.join(look, 'beside_the_originals.png'), cols=6); print(len(r), 'textures', cats, 'problems:', bad)
