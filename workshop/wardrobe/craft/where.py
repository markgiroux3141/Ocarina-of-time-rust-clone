import os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); SHELF = os.path.dirname(HERE); ROOT = os.path.abspath(os.path.join(SHELF, '..', '..'))
EXTRACTED = os.path.join(ROOT, 'extracted'); OUT = os.path.join(ROOT, 'out', 'workshop', 'wardrobe')
_c = os.path.join(ROOT, 'workshop', 'creatures', 'craft')      # Body, the .glb it's written as, how it's drawn, how pictures are painted
if _c not in sys.path: sys.path.insert(1, _c)
