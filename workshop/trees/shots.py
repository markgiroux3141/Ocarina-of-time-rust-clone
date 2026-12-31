"""python workshop/trees/shots.py OUT.png COLUMNS PLACE:from:towards ...: pictures of the trial's world, side by side, without the black bars"""
import os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path[:0] = [os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'buildings')]
import photo
from PIL import Image
def shots(A, world='out/worlds/trees'):
    with ThreadPoolExecutor(5) as ex: return [Image.open(p).convert('RGB').crop((0, 96, 960, 624)) for p in ex.map(lambda q: photo.shot(world, q[1], q[0], f'trees{os.getpid()}_'), enumerate(A))]
if __name__ == '__main__':
    n = int(sys.argv[2]); P = shots(sys.argv[3:]); s = Image.new('RGB', (966 * n - 6, 534 * -(-len(P) // n) - 6)); [s.paste(p, (i % n * 966, i // n * 534)) for i, p in enumerate(P)]; s.save(sys.argv[1])
