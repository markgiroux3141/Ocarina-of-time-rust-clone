"""Writes Saria in her outfits as .glb files: python workshop/wardrobe/make.py [OUTFIT ...]     (all of outfits.py's F without one)

Into out/workshop/wardrobe, with all her movements. It needs extracted/ (cargo run --release -p oot_extract), which comes from your own ROM."""
import os, sys
from concurrent.futures import ProcessPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'craft')]
from where import OUT
import outfits, glb
def one(name): b = outfits.F[name]().finish(); p = os.path.join(OUT, name + '.glb'); glb.write(b, p, None, (outfits.F[name].__doc__ or '').strip()); return f'{p}: {len(b.F)} triangles, {len(b.moves)} movements'
if __name__ == '__main__':
    A = sys.argv[1:] or list(outfits.F); no = [a for a in A if a not in outfits.F]
    if no: sys.exit(f'no outfit {", ".join(no)}; there are {", ".join(outfits.F)}')
    os.makedirs(OUT, exist_ok=True)
    with ProcessPoolExecutor(min(6, len(A))) as ex: print(*ex.map(one, A), sep='\n')
