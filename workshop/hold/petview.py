"""python workshop/hold/petview.py OUT.png [free]: every Goron on his chain, from close by; free: Link knocks the ring off the wall himself"""
import os, subprocess, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [os.path.join(SHOP, d) for d in ('craft', 'hold')]; os.environ['WORKSHOP_WORLD'] = 'hold'
import winding as W, pets
V = []; free = 'free' in sys.argv
for i, (n, (k, b, *_)) in enumerate(pets.PETS.items()):
    f = W.frame(W.RING[k] + W.WIDE, b, W.level(k)); x = 34 if i % 2 else -34; c = lambda p: ','.join(f'{v:.0f}' for v in p)
    if free: V.append(f"{c(f(x, 4, 62))},{b % 360:.0f}:{sys.argv[sys.argv.index('free') + 1]}:n12,b3,n22,b3,n22,b3,n400:{c(f(x * 3.2, 90, 230))}:{c(f(0, 40, 30))}")
    else: V.append(f"{c(f(x, 4, 330))},{b % 360:.0f}:70::{c(f(x * 1.6, 74, 210))}:{c(f(0, 40, 30))}")
subprocess.run([sys.executable, os.path.join(SHOP, 'look.py'), 'hold/winding', sys.argv[1], *V])
