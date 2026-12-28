"""The face at the end of the nave: a relief sculpted in numbers, painted and lit from its own shape."""
from level import *
from mesh import *
import mats
FW, FH = 520, 474; Y0 = W
def sculpt(x, v):
    """how far it stands out of the wall; x from its middle, v above the causeway"""
    g = lambda a, b, sa, sb: np.exp(-((x - a) / sa) ** 2 - ((v - b) / sb) ** 2); G = lambda a, b, sa, sb: g(a, b, sa, sb) + g(-a, b, sa, sb); ax = np.abs(x)
    w = np.interp(v, [-90, -40, 20, 90, 170, 250, 320, 370, 400], [92, 122, 146, 168, 184, 186, 164, 120, 40]); r = np.clip(ax / w, 0, 1); d = 128 * np.sqrt(np.maximum(1 - r ** 2.3, 0)); d = d * np.interp(v, [-90, -30, 330, 400], [.86, 1, .97, .55])
    d += 20 * np.exp(-((v - (292 + .20 * (90 - ax))) / 17) ** 2) * sm(165, 110, ax) + 15 * np.exp(-((v - 300 - 10) / 24) ** 2 - (ax / 26) ** 2)      # brows, drawn up in the middle
    d -= 74 * G(80, 236, 50, 40) ** 1.3; d += 15 * G(134, 176, 34, 24); d -= 34 * G(122, 92, 30, 62)                       # sockets, cheekbones, hollow cheeks
    no = np.clip((v - 146) / 90, 0, 1); d += (v > 128) * 44 * np.exp(-(x / (30 - 13 * no)) ** 2) * sm(262, 176, v) * sm(130, 158, v); d += 13 * G(21, 157, 11, 10); d -= 40 * G(12, 143, 7.5, 6)      # nose
    fold = np.abs(ax - (34 + (160 - v) * .62)); d -= 14 * np.exp(-(fold / 6) ** 2) * sm(168, 150, v) * sm(30, 70, v); e = np.hypot(x / 65, np.where(v > 40, (v - 40) / 79, (v - 40) / 102)); d += 15 * np.exp(-((e - 1.16) / .085) ** 2) - 9 * np.exp(-((e - 1.36) / .06) ** 2) - 5 * np.exp(-((e - 1.55) / .05) ** 2); k = sm(1.15, .985, e); d = d * (1 - k) + 90 * k
    lid = np.hypot((ax - 80) / 41, (v - 236) / 34); d += 17 * np.exp(-((lid - 1.02) / .13) ** 2) - 6 * np.exp(-((lid - 1.38) / .07) ** 2) - 5 * np.exp(-((lid - 1.62) / .06) ** 2); 
    for j, vv in enumerate((330, 344, 359)): d -= 5.5 * np.exp(-((v - vv - .10 * (70 - ax) - 3 * np.sin(x / 17 + j)) / 3.2) ** 2) * sm(120, 90, ax)
    return d, e, lid
def face():
    D_ = .55; w, h = round(FW * D_), round(FH * D_); t = T(w, h, 77); x = t.x / D_ - FW / 2; v = (FH - t.y / D_) + Y0 - Y; wx, wy = 5 * t.nz(40, p=4.5), 5 * t.nz(40, p=4.5); d, e, lid = sculpt(x + wx, v + wy); n1, n2, n3 = t.nz(40, p=3), t.nz(14, p=3), t.nz(4, p=2.2); hh = d * D_ + .8 * n2 + .28 * n3; ve = sm(.955, .99, t.warp(t.ridge(46, p=4.3), 4, 16)); hh = hh + 1.2 * ve
    dx, dy = np.gradient(gaussian_filter(hh, 1.2), 1 / S)[::-1]; dx, dy = np.clip(dx, -3, 3), np.clip(dy, -3, 3); nz = np.sqrt(dx ** 2 + dy ** 2 + 1); N = np.stack([-dx / nz, dy / nz, -1 / nz], -1); v_ = .60 + .035 * n1 + .05 * n2 + .05 * n3 + (t.lit(hh, .5) - .5) * .35; c = ramp(v_, '#0c0a0a', '#3c3632', '#847a6c', '#bcae98', '#e0d6c0'); c = mix(c, c * [1.05, .66, .60], np.clip(sm(1.7, 1.02, e) + sm(1.7, 1.0, lid), 0, 1) * .75); c = mix(c, c * [.6, .6, .85], ve * .7)
    cav = sum(np.clip((hh - t.blur(hh, r_)) / (r_ * 1.1), -1, .5) * k for r_, k in ((2, .35), (6, .55), (16, .7))); c = c * np.clip(1 + cav, .10, 1.35)[..., None]
    ax = np.abs(x); s = sm(-.2, 1.2, t.nz(3.5, 90, p=2.6)); tear = np.exp(-((ax - 80 + 6 * np.sin(v / 30)) / 21) ** 2) * sm(222, 205, v) * sm(-30, 130, v) * (.35 + .75 * s); c = mix(c, ramp(.40 + .2 * n3, *BLOOD), np.clip(tear, 0, 1) * .92); lip = sm(1.22, 1.02, e); c = mix(c, c * [.62, .30, .28], lip * .8); dr = np.exp(-(ax / 74) ** 2) * sm(-30, -60, v) * s; c = mix(c, ramp(.4 + .2 * n3, *BLOOD), np.clip(dr, 0, 1) * .8); mo = sm(1.0, 1.9, n1 + .4 * n2); c = mix(c, c * [.30, .36, .28], mo * .6)
    # stitched to the wall round its edge
    g = 2; P = np.stack([x[S//2::S * g, S//2::S * g] + NX, v[S//2::S * g, S//2::S * g] + Y, 3389 - d[S//2::S * g, S//2::S * g]], -1); Nn = norm(N[S//2::S * g, S//2::S * g]); L = light_at(P.reshape(-1, 3), Nn.reshape(-1, 3), ROOM['nave']['amb'], 12).reshape(P.shape); L = full(L, w, h); out = expose(np.clip(lib.box(np.clip(c, 0, 1), S), 0, 1) * L, dict(gain=1.25))
    m = 124; xs = np.linspace(-FW / 2 + 2, FW / 2 - 2, m); vs = np.linspace(Y0 - Y + 2, Y0 - Y + FH - 2, m); XX, VV = np.meshgrid(xs, vs); at = lambda a: full(a, w, h); px = lambda a: map_coordinates(a, [((FH - (VV - Y0 + Y)) * D_) * S, ((XX + FW / 2) * D_) * S], order=1, mode='nearest'); d_, e_ = px(d), px(e); inn = e_ < .97
    for _ in range(60): g_ = e_ < .97; XX = np.where(g_, XX * 1.02, XX); VV = np.where(g_, 40 + (VV - 40) * 1.02, VV); e_ = px(e)
    e0 = np.where(inn, 0, 1); d_ = px(d); V = np.stack([XX + NX, VV + Y, 3389.5 - d_], -1); F, U = [], []; uv = np.stack([(XX + FW / 2) / FW, (FH - (VV - Y0 + Y)) / FH], -1)
    keep = (d_ > 3) & (e_ > .95)
    for i in range(m - 1):
        for j in range(m - 1):
            q = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            if not any(e0[a] for a in q) or max(d_[a] for a in q) < 2: continue
            for tr in ((0, 2, 1), (0, 3, 2)): F.append([q[a][0] * m + q[a][1] for a in tr]); U.append([uv[q[a]] for a in tr])
    return (V.reshape(-1, 3), np.tile([0, 0, -1.], (m * m, 1)), np.array(F), np.array(U), 'face', 1.), out
if __name__ == '__main__':
    import sys; m, o = face(); i = Image.fromarray((np.clip(o, 0, 1) * 255).astype(np.uint8)); i.resize((i.width * 3, i.height * 3), 0).save(sys.argv[1]); a = m[0][m[2]]; print(len(m[2]), np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0])[:, 2].mean())
