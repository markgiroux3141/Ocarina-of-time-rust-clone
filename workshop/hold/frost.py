"""One of the stone people as he looks who hasn't moved for years: grey as the statues beside him, with snow on whatever looks up. frost.coat('gateplate') makes own model gateplate_snow of a world's gateplate"""
import io, json, os, struct
import numpy as np
from PIL import Image
KIND = {5126: np.float32, 5121: np.uint8, 5123: np.uint16}
def coat(world, who, snow=.50, body=(.40, .43, .45), top=(.93, .96, 1.), name='_snow'):
    """the same one as a statue: all stone, with snow on what looks up, or moss"""
    b = open(os.path.join(world, 'models', who + '.glb'), 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); B = bytearray(b[28 + n:])
    def seen(i):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; t = KIND[a['componentType']]; w = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4)[a['type']]; return np.frombuffer(bytes(B), t, a['count'] * w, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, w), t
    for m in j['meshes']:          # what looks up is as light as its picture, the rest a good deal darker: the picture itself is nearly white
        for p in m['primitives']:
            N, _ = seen(p['attributes']['NORMAL']); C, t = seen(p['attributes']['COLOR_0']); full = 1. if t == np.float32 else float(np.iinfo(t).max); c = C.astype(float) / full; c = c / max(np.percentile(c[:, :3], 98), .2); g = np.clip(c[:, :3].mean(1, keepdims=True), 0, 1); k = np.clip((N[:, 1:2] - snow) / .16, 0, 1); q = g * np.array(body) * (1 - k) + np.array(top) * (.80 + .20 * g) * k; o = C.copy(); o[:, :3] = np.clip(q, 0, 1) * full; a = j['accessors'][p['attributes']['COLOR_0']]; v = j['bufferViews'][a['bufferView']]; at = v.get('byteOffset', 0) + a.get('byteOffset', 0); r = o.astype(t).tobytes(); B[at:at + len(r)] = r
    for im in j['images']:
        v = j['bufferViews'][im['bufferView']]; o = v.get('byteOffset', 0); p = Image.open(io.BytesIO(bytes(B[o:o + v['byteLength']]))).convert('RGBA'); a = np.asarray(p).astype(float); g = a[..., :3].mean(-1); g = np.clip(205 + (g - g.mean()) * 1.1, 60, 255); a[..., :3] = g[..., None]; f = io.BytesIO(); Image.fromarray(a.astype(np.uint8)).save(f, 'png'); B += b'\0' * (-len(B) % 4); v['byteOffset'], v['byteLength'] = len(B), len(f.getvalue()); B += f.getvalue()
    B += b'\0' * (-len(B) % 4); j['buffers'][0]['byteLength'] = len(B); J = json.dumps(j).encode(); J += b' ' * (-len(J) % 4); open(os.path.join(world, 'models', who + name + '.glb'), 'wb').write(struct.pack('<4sII', b'glTF', 2, 28 + len(J) + len(B)) + struct.pack('<I4s', len(J), b'JSON') + J + struct.pack('<I4s', len(B), b'BIN\0') + bytes(B)); return who + name
