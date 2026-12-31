"""Where buildings stand: it works out the light, the dirt and the moss for everything that's there together, and writes the place.

    s = Site('village', sun=(.45, .8, .55), ground=lambda x, z: 0 * x, weather=dict(moss=.4))
    s.put(cottage.outside(), (0, 0, -300), 15, 'cottage')
    s.write(...)"""
import json, os, sys, time
import numpy as np
from numpy.lib.stride_tricks import as_strided
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [p for p in (SHOP, os.path.join(SHOP, 'craft')) if p not in sys.path]
import land, lib
from land import noise, Light, Level
from lib import sm, mix, ramp, hexc
from scipy.ndimage import gaussian_filter
from buildings import form, skins, skins2
from buildings.form import Build, Chart, yaw, vec
ROOT = os.path.dirname(SHOP); KEEP = os.path.join(ROOT, 'out', 'workshop', 'buildings'); os.makedirs(KEEP, exist_ok=True)
CLEAR = dict(damp=.45, grime=.6, moss=0., green=.4, sand=0., snow=0., sandcol='#cfa66c')
def box(a, k): return a.reshape(a.shape[0] // k, k, a.shape[1] // k, k, -1).mean((1, 3))
def bearing(d): return round(float(np.degrees(np.arctan2(d[0], -d[2])) % 360), 2)
class Site:
    def __init__(s, name, sun=(.45, .80, .55), ground=None, weather=None, inside=False, amb=(.17, .15, .13), light={}):
        s.name, s.sun, s.ground, s.weather, s.inside, s.amb, s.light = name, sun, ground, {**CLEAR, **(weather or {})}, inside, np.array(amb, float), light; s.charts, s.lamps, s.boxes, s.things, s.spawns, s.doorways = [], [], [], [], {}, []; s.movers = {}; s.shine = 1.; land.swatches(KEEP)
    def add(s, b, M, at, base, weather, name):
        for c in b.charts: s.charts.append((c.moved(M, at), {**s.weather, **(weather or {})}, base, name))
        s.boxes += [(P @ M.T + at, f) for P, f in b.boxes]; s.lamps += [(M @ p + at, col, r, t) for p, col, r, t in b.lamps]
    def put(s, b, at=(0, 0, 0), turn=0., name='house', weather=None, inside=None, prefab='doors/field', gone=False, to=None):
        """a building where it stands. inside: the place its door leads to (left out: name + '_inside'); to: exactly where, as place.spawn; gone: its doors lead nowhere"""
        M, at = yaw(turn), np.array(at, float); s.add(b, M, at, at, weather, name)
        for d in b.doorways:
            o = M @ d['out']; f = bearing(o); q = name if d['name'] == 'door' else f"{name}_{d['name']}"; goes = to or f"{inside or name + '_inside'}.{d['name']}"; P = lambda p: (M @ p + at).round(2).tolist()
            s.spawns[q] = dict(at=P(d['front']), facing=f, walks_in=d['walks']); s.doorways.append(dict(name=q, at=P(d['at']), facing=f))
            if gone: continue
            if d['open']: s.things.append(dict(id=q + '_way', prefab='exits/box', at=P(d['exit']), facing=f, settings=dict(to=goes, size=[d['size'][0], d['size'][1], 30])))
            else: s.things.append(dict(id=q + '_door', prefab=prefab, at=P(d['at']), facing=f, settings=dict(leads_to=goes)))
        called = {}      # two of a kind in one room are two things: the second globe is globe2
        for m in b.movers:
            i = next(i for i in (m['id'], *(f"{m['id']}{k}" for k in range(2, 99))) if f'{name}_{i}' not in s.movers); called[m['id']] = i; m = dict(m, id=i, values={k: '~' + called.get(v[1:], v[1:]) if isinstance(v, str) and v[:1] == '~' else v for k, v in m['values'].items()})
            o = M @ m['at'] + at; n = f"{name}_{m['id']}"; s.movers[n] = (o, turn, m); s.add(m['build'], M, o, at, weather, 'model:' + n)
        for t in b.things: s.things.append({**t, 'id': f"{name}_{t['id']}", 'at': (M @ np.array(t['at'], float) + at).round(2).tolist(), 'facing': (t.get('facing', 0) - turn) % 360})
        return s
    # ---------------------------------------------------------------- painting
    def paint(s):
        t = time.time(); solid, leaf = [], []; J = []
        for c, wt, base, name in s.charts:
            V, F, uv = c.mesh()
            shuts = name.startswith('model:') and s.movers[name[6:]][2]['script'] in ('open', 'door', 'break', 'leaf')      # what will open or be gone mustn't leave the dark behind that it made
            if len(F) and not c.k.get('flow') and not shuts: (leaf if c.k.get('leafy') else solid).append(V[F]) if not (c.two or c.k.get('clear')) else 0
            J.append((V, F, uv))
        for P, _ in s.boxes: pass
        s.rays = Light(np.concatenate(solid), np.concatenate(leaf) if leaf else None, sun=s.sun or (.45, .8, .55), **s.light); G = []
        for c, wt, base, name in s.charts:      # where each texel lies
            if not c.draw or c.k.get('flow'): G.append(None); continue
            W, H = c.size; w, h = [int(np.clip(np.ceil(x * form.DENS * c.dens), 3, 2040)) for x in (W, H)]; u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h); P = c.pts(u, v).astype(np.float32)
            if c.polys is not None or c.flat is not None or (len(c.us) == 2 and len(c.vs) == 2): N = np.cross(P[-1, 0] - P[0, 0], P[0, -1] - P[0, 0]); N = np.broadcast_to(N / max(np.linalg.norm(N), 1e-9), P.shape)
            else: N = land.normals(gaussian_filter(P, (1.2, 1.2, 0), mode='nearest'))
            bad = ~(np.linalg.norm(N, axis=-1) > .5); N = np.where(bad[..., None], [0, 1., 0], N) if bad.any() else N      # at a point where all meets
            G.append((P, N, w, h)); R_ = P      # the light starts from the net, not from the smooth shape behind it: else its own flat pieces shade it
            if c.polys is None and (len(c.us) > 2 or len(c.vs) > 2): R_ = s.net(c, u, v).astype(np.float32); R_ = R_ + N * np.where(np.abs(R_ - P).max() > .3, 1.2, 0.)
            G[-1] = (P, N, w, h, R_)
        todo = [i for i, g in enumerate(G) if g]; step = 3; sk, nr, sn = s.over(todo, G, step)
        s.pics = {}
        for i in todo: s.pics[i] = s.one(i, *s.charts[i][:3], *G[i][:4], sk[i], nr[i], sn[i])
        s.meshes = J; print(f'{s.name}: {len(todo)} charts, {sum(g[2] * g[3] for g in G if g)} texels, {sum(len(j[1]) for j in J)} triangles, {time.time() - t:.0f} s', flush=True)
    def net(s, c, u, v):
        """where these spots lie on the triangles themselves"""
        U, V = np.meshgrid(c.us, c.vs); Q = c.pts(U, V); j = np.clip(np.searchsorted(c.us, u, 'right') - 1, 0, len(c.us) - 2); i = np.clip(np.searchsorted(c.vs, v, 'right') - 1, 0, len(c.vs) - 2); a = ((u - c.us[j]) / (c.us[j + 1] - c.us[j]))[..., None]; b = ((v - c.vs[i]) / (c.vs[i + 1] - c.vs[i]))[..., None]; A, B, C, D = Q[i, j], Q[i, j + 1], Q[i + 1, j + 1], Q[i + 1, j]
        return np.where(a > b, A + (B - A) * a + (C - B) * b, A + (D - A) * b + (C - D) * a)
    def over(s, todo, G, step):
        """sky, closeness and sun, for all of them at once"""
        A, B, sa, sb = [], [], [], []
        for i in todo:
            _P, N, w, h, *P = G[i]; P = P[0] if P else _P; off = 1.5 if w > 8 else .6; a = slice(min(step // 2, h // 2), None, step), slice(min(step // 2, w // 2), None, step); A.append(((P + N * off)[a].reshape(-1, 3), N[a].reshape(-1, 3))); sa.append(P[a].shape[:2]); B.append(((P + N * off).reshape(-1, 3), N.reshape(-1, 3))); sb.append((h, w))
        cat = lambda L: [np.concatenate([x[k] for x in L]) for k in (0, 1)]; pa, na = cat(A); pb, nb = cat(B); ca, cb = np.cumsum([len(x[0]) for x in A])[:-1], np.cumsum([len(x[0]) for x in B])[:-1]; sky, near = s.rays.sky(pa, na, 48); L = np.zeros((len(pb), 3)); sun = s.rays.sunny(pb, nb, 5) if s.sun else np.zeros(len(pb)); r = np.random.default_rng(4)
        for p, col, R, _t in s.lamps:
            d = p - pb; l = np.linalg.norm(d, axis=1); m = np.nonzero(l < R * 3.4)[0]
            if not len(m): continue
            for k in range(4): q = d[m] + r.normal(0, 3.5, 3); ll = np.linalg.norm(q, axis=1); q = q / ll[:, None]; see = s.rays.solid.far(pb[m], q, np.maximum(ll - 7, 1)) >= np.maximum(ll - 7, 1) - .01; nd = np.clip((q * nb[m]).sum(-1) * .85 + .15, 0, 1); L[m] += (nd * see / (1 + (ll / R) ** 2) * np.clip(1 - (ll / (R * 3.4)) ** 2, 0, 1) / 4)[:, None] * col
        f = lambda x, c, sh: [y.reshape(z + x.shape[1:]) for y, z in zip(np.split(x, c), sh)]; sk, nr, sn, ll = f(sky, ca, sa), f(near, ca, sa), f(sun, cb, sb), f(L, cb, sb); return {i: land.up(a, G[i][0].shape[:2]) for i, a in zip(todo, sk)}, {i: land.up(a, G[i][0].shape[:2]) for i, a in zip(todo, nr)}, {i: (a, b) for i, a, b in zip(todo, sn, ll)}
    def one(s, i, c, wt, base, P, N, w, h, sky, near, sun_):
        sun, lamps = sun_; nm, kw = c.skin if isinstance(c.skin, tuple) else (c.skin, {}); f = skins.SKIN[nm]; kw = {**c.k, **kw}; S = getattr(f, 'fine', 3); q = skins.Q(); q.W, q.H = c.size; u, v = np.meshgrid((np.arange(w * S) + .5) / (w * S), (np.arange(h * S) + .5) / (h * S)); q.P = c.pts(u, v); q.U, q.V = u * q.W, v * q.H; q.at, q.seed, q.k = base, float(kw.get('seed', i)), kw; r = f(q, **{k: x for k, x in kw.items() if k != 'seed'}); col, hh = box(np.clip(r[0], 0, 1), S), box(np.broadcast_to(r[1], q.U.shape), S)[..., 0]; ex = r[2] if len(r) > 2 else {}
        y = P[..., 1] - (s.ground(P[..., 0], P[..., 2]) if s.ground is not None else base[1]); k = c.wear; up = N[..., 1]; side = sm(.75, .35, np.abs(up)); n1, n2, n3 = noise(P, 60, 3, 301), noise(P, 14, 3, 302), noise(P, (5, 130, 5), 3, 303); shut = 1 - near
        if k:
            a = np.exp(-np.maximum(y, 0) / 20) * (.8 + .3 * n2) * wt['grime'] * side * k; col = mix(col, col * np.array([.46, .41, .33]), np.clip(a, 0, .9)); a = sm(.25, .75, shut + .10 * n2) * wt['grime'] * .75 * k; col = mix(col, col * np.array([.55, .50, .42]), np.clip(a, 0, .85))
            a = sm(.25, 1.5, n3 + .35 * n2) * wt['damp'] * side * k * .6; col = col * (1 - .55 * a)[..., None]
            if wt['green']: a = sm(.35, 1.3, .95 * np.exp(-np.maximum(y, 0) / 34) + .7 * shut + .4 * n1 + .25 * n2 - .1) * wt['green'] * k; col = mix(col, col * np.array([.62, .80, .42]), np.clip(a, 0, 1))
            if wt['moss']:
                m = 1.05 * sm(.15, .75, up) * (.55 + .45 * (1 - sun)) + .55 * np.exp(-np.maximum(y, 0) / 26) + .55 * shut + .42 * n1 + .28 * n2 - .10 * hh - (1.50 - 1.10 * wt['moss']); a = sm(0, .30, m) * k; mc, mh = land.lay('moss', *s.across(P, N), n1); col = mix(col, mc * np.array([1.12, .98, .66]), a); hh = hh * (1 - a) + (mh * .8 + .8) * a
            if wt['sand']:
                m = np.exp(-np.maximum(y - 3, 0) / 9) * side + .8 * sm(.5, .95, up) * (.4 + .6 * shut) + .22 * n1 + .16 * n2 - (1.35 - .85 * wt['sand']); a = sm(0, .28, m) * k; col = mix(col, hexc(wt['sandcol']) * (1 + .06 * n2)[..., None], a * .9); hh = hh * (1 - a) + a * 1.
            if wt['snow']:
                m = 1.5 * sm(.30, .62, up) * sm(.18, .5, sky) + .75 * np.exp(-np.maximum(y, 0) / 9) * side + .20 * n1 + .14 * n2 - (1.42 - .75 * wt['snow']); a = sm(0, .10, m); col = mix(col, np.array([.77, .83, .92]) * (.96 + .08 * n1 + .05 * n2)[..., None], a); hh = hh * (1 - a) + a * (3.2 + .5 * n1)
        p = 1 / (form.DENS * c.dens); gy, gx = np.gradient(gaussian_filter(hh, .35)); Tu, Tv = np.gradient(P, axis=1), np.gradient(P, axis=0); Tu = Tu / np.maximum(np.linalg.norm(Tu, axis=-1, keepdims=True), 1e-6); Tv = Tv / np.maximum(np.linalg.norm(Tv, axis=-1, keepdims=True), 1e-6); g = .62; M = N - g * gx[..., None] * Tu - g * gy[..., None] * Tv; M /= np.linalg.norm(M, axis=-1, keepdims=True); cav = np.clip(1 + .15 * (hh - gaussian_filter(hh, 2.2)), .55, 1.12)
        if c.two: M = M + vec(0, .9, 0); M /= np.linalg.norm(M, axis=-1, keepdims=True)
        if s.inside:
            wall = np.clip((M * N).sum(-1), .3, 1) ; rel = (1 + .55 * ((M - N) @ np.array([-.35, .75, .45])))[..., None]; L = (s.amb * (.72 + .28 * M[..., 1:2]) * (.18 + .82 * near)[..., None] + lamps * (.35 + .65 * near)[..., None]) * rel * cav[..., None]
            if s.sun: L = L + (np.clip(M @ s.rays.sun, 0, 1) * sun)[..., None] * np.array([1.5, 1.25, .85]) * s.shine
            o = 1 - np.exp(-col * L * 2.6)
        else: o = col * (s.rays.mix(M, sun, sky, near * cav) + lamps * .55) * 1.30
        if 'glow' in ex: o = o + box(ex['glow'], S)
        if c.k.get('rooted'): o = s.rooted(o, P, N, c.k['rooted'])
        g_ = (o @ np.array([.3, .59, .11]))[..., None]; o = land.finish(g_ + (o - g_) * (.96 if s.inside else .88)); return (o, box(np.asarray(ex['a'], float), S)[..., 0]) if 'a' in ex else (o, None)
    def rooted(s, o, P, N, far):
        """a thing that comes out of another: what lies within that one, no deeper than `far`, is as black as can be, and shows as a ragged line where they meet. It takes the colour of what's next to it instead"""
        from scipy.ndimage import binary_dilation, distance_transform_edt
        hid = (s.rays.solid.far((P + N * .1).reshape(-1, 3).astype(np.float32), N.reshape(-1, 3).astype(np.float32), float(far)) < far - .01).reshape(P.shape[:2]); hid = binary_dilation(np.pad(hid, 1, 'edge'), iterations=1 if min(P.shape[:2]) < 24 else 2)[1:-1, 1:-1]
        if not hid.any() or hid.all(): return o
        i = distance_transform_edt(hid, return_distances=False, return_indices=True); return o[i[0], i[1]]
    def across(s, P, N):
        """places on a swatch, seen from whichever side it's flattest"""
        a = np.abs(N).argmax(-1); k = form.DENS; return np.where(a == 0, P[..., 2], P[..., 0]) * k, np.where(a == 1, P[..., 2], -P[..., 1]) * k
    # ---------------------------------------------------------------- the file
    FIRES = {'flame': {}, 'ghostfire': dict(inner='#e8ffb0', outer='#108848')}
    def burning(s, L, ids_, at=None, turn=0.):
        """crossed cards with a flame on them only say where one is: the game draws it, and it burns. Gives back the other charts"""
        rest, C = [], []
        for i in ids_:
            c = s.charts[i][0]; n = c.skin[0] if isinstance(c.skin, tuple) else c.skin
            if n not in s.FIRES or s.meshes[i] is None: rest.append(i); continue
            V = s.meshes[i][0]; V = V if at is None else ((V - at) @ yaw(turn)) * [-1, 1, -1]; y0, y1 = V[:, 1].min(), V[:, 1].max(); f = V[V[:, 1] < y0 + .02 * (y1 - y0) + 1e-6]; C.append((n, f.mean(0), y1 - y0, float(np.linalg.norm(np.ptp(f, axis=0))), s.charts[i][3]))
        while C:       # those that stand in one another are one fire
            n, p, h, w, name = C.pop(0); G = [(p, h, w)]; k = 0
            while k < len(G):
                near = [c for c in C if c[0] == n and c[4] == name and np.linalg.norm(c[1] - G[k][0]) < .45 * max(c[3], G[k][2])]; C = [c for c in C if not any(c is q for q in near)]; G += [c[1:4] for c in near]; k += 1
            P = np.array([g[0] for g in G]); W_ = max(g[2] for g in G); across = float(np.linalg.norm(np.ptp(P, axis=0)[[0, 2]])); H = max(g[1] for g in G); one_ = across < .22 * W_; o = P.mean(0); o[1] = P[:, 1].min()
            L.flame(o, H * 1.12, (W_ if one_ else W_ + across) * .92, tongues=1 if one_ else int(np.clip(round(1.5 + across / W_ * 2), 2, 7)), **s.FIRES[n])
        return rest
    def pack(s, L, ids_, at=None, turn=0.):
        """the pictures of these charts on as few sheets as it takes, and their meshes. at: about there, half a turn round, as a figure's model is drawn"""
        ids_ = s.burning(L, ids_, at, turn); PAD = 2; area = sum((s.pics[i][0].shape[0] + 4) * (s.pics[i][0].shape[1] + 4) for i in ids_ if i in s.pics); SIZE = 2048 if area > 700000 else (1024 if area > 160000 else 512); SIZE = max([SIZE] + [2048 for i in ids_ if i in s.pics and max(s.pics[i][0].shape[:2]) + 4 > SIZE])
        for cut in (0, 1, 2):       # whole, with holes, clear
            ids = sorted([i for i in ids_ if i in s.pics and (2 if s.charts[i][0].k.get('clear') else int(s.pics[i][1] is not None)) == cut], key=lambda i: -s.pics[i][0].shape[0]); pages = []; X = Y = top = 0
            for i in ids:
                o, a = s.pics[i]; h, w = o.shape[:2]; pw, ph = w + 2 * PAD, h + 2 * PAD
                if not pages or X + pw > SIZE: X, Y, top = 0, Y + top, 0
                if not pages or Y + ph > SIZE: pages.append([np.zeros((SIZE, SIZE, 4), np.uint8), [], 0]); X = Y = top = 0
                im = np.dstack([o, np.full((h, w), 255, np.uint8) if a is None else np.where(a > .5, 255, 0).astype(np.uint8)]); pages[-1][0][Y:Y + ph, X:X + pw] = np.pad(im, ((PAD, PAD), (PAD, PAD), (0, 0)), 'edge'); pages[-1][1].append((i, X + PAD, Y + PAD, w, h)); X += pw; top = max(top, ph); pages[-1][2] = Y + top
            for n, (im, put_, high) in enumerate(pages):
                m = f'{("all", "cut", "clear")[cut]}{n}'; im = im[:high]; L.mat(m, im if cut == 1 else im[..., :3], ('opaque', 'cutout', 'blend')[cut], 'clamp', opacity=.80, two=bool(cut))
                for i, x, y, w, h in put_:
                    V, F, uv = s.meshes[i]; c = s.charts[i][0]; V = V if at is None else ((V - at) @ yaw(turn)) * [-1, 1, -1]; L.add(s.charts[i][3].split(':')[-1], V, F, np.stack([(x + uv[:, 0] * w) / SIZE, (y + uv[:, 1] * h) / high], -1), 1., m, c.solid if at is None else None)
    def flows(s, L):
        """what falls or runs: a picture that repeats and moves. A chart's flow: how fast, right and up, in 256ths of its picture an update; what falls has a minus"""
        for i, (c, _w, _b, name) in enumerate(s.charts):
            if c.k.get('flow') and not name.startswith('model:'): nm = c.skin; f = c.k['flow']; V, F, uv = s.meshes[i]; L.mat(f'{nm}_{f[0]}_{f[1]}'.replace('-', 'm'), (skins2.flow_(nm) * 255).astype(np.uint8), 'blend', 'repeat', opacity=c.k.get('opacity', .72), two=True, scroll=(f[0], -f[1])); L.add(name, V, F, np.stack([uv[:, 0] * max(1, round(c.size[0] / 110)), uv[:, 1] * c.size[1] / 230], -1), 1., f'{nm}_{f[0]}_{f[1]}'.replace('-', 'm'), c.solid)
    def shape(s, path, start=(0, 0, 0)):
        s.paint(); L = Level(path); s.pack(L, [i for i, c in enumerate(s.charts) if not c[3].startswith('model:')])
        s.flows(L)
        for n, (o, turn, m) in s.movers.items():
            W_ = os.path.dirname(os.path.dirname(os.path.dirname(path)));      # its model is this place's own: the light on it is painted, and the same thing stands elsewhere too
            own_ = f'{s.name}_{n}'; q = os.path.join(W_, 'models', own_); os.makedirs(os.path.dirname(q), exist_ok=True); D = Level(q); s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:' + n], o, turn); D.save('', (0, 0, 0), theme='kakariko'); json.dump(dict(about='Written by workshop/buildings. This file only gives its name: building it in the editor replaces the model by a box.', theme='kakariko', parts=[dict(box=[4, 4, 4], material='kakariko:wall')]), open(q + '.json', 'w'), indent=1)
            os.makedirs(os.path.join(W_, 'scripts'), exist_ok=True); sc = next(f for f in (os.path.join(SHOP, d_, 'scripts', m['script'] + '.luau') for d_ in ('buildings', 'objects', 'hold')) if os.path.exists(f)); own = n[:len(n) - len(m['id'])]; open(os.path.join(W_, 'scripts', m['script'] + '.luau'), 'w', newline='\n').write(open(sc).read()); s.things.append(dict(id=n, prefab='scripted/figure', at=o.round(2).tolist(), facing=-turn % 360, settings=dict(script=m['script'], model='own/' + own_, scale=1, radius=0, stands=False, shadow=0, remembered=False, values={k: own + v[1:] if isinstance(v, str) and v[:1] == '~' else v for k, v in m['values'].items()}) | m.get('settings', {})))
        for i, (c, _, _, name) in enumerate(s.charts):
            if not c.draw and c.solid: V, F, uv = s.meshes[i]; L.add(name + '_solid', V, F, solid=c.solid)
        for P, f in s.boxes:
            for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]):
                q = P[a]; nrm = np.cross(q[1] - q[0], q[2] - q[0]); q = q if nrm @ (q.mean(0) - P.mean(0)) > 0 else q[::-1]; L.add('boxes', q, [[0, 1, 2], [0, 2, 3]], solid=f)
        L.save(s.name, start); print(f'{s.name}: {len(L.points)} solid points', flush=True); return s
    def write(s, world, like, spawn=None, things=(), lights=True, **k):
        """the place, whole: its shape, its doors and what else there is"""
        d = os.path.join(world, 'places', s.name); os.makedirs(d, exist_ok=True); st = spawn or next(iter(s.spawns.values())); s.shape(os.path.join(d, 'model'), st['at']); T = list(things) + s.things
        if lights: T += [dict(id=f'lamp_{i}', prefab='lights/lamp', at=p.round(1).tolist(), settings=dict(color='#%02x%02x%02x' % tuple(int(np.clip(x, 0, 1) * 255) for x in col / max(col.max(), 1)), reach=int(r * 2.6))) for i, (p, col, r, t) in enumerate(s.lamps) if t]
        if like == 'links_house' and any('enemy' in str(t.get('prefab')) for t in T): print(f'  {d}: enemies here, and in a place like links_house sword and slingshot are put away')
        json.dump(dict(like=like, spawns={'start': st, **s.spawns}, things=T, **k), open(os.path.join(d, 'place.json'), 'w'), indent=1)
