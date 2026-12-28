"""The Gullet, room by room. It starts as a building and slowly stops being one."""
from core import *
R = np.random.default_rng(11)
NX = 112; Y = -168; W = Y - 74; BY = Y + 24; BZ = 4210
exec(compile(open(os.path.join(HOME, f'rooms_{PART}.py'), encoding='utf8').read(), f'rooms_{PART}.py', 'exec'))
