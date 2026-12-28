"""Where things are. make.py says which world and which place, in the environment, so that the processes it starts know too."""
import os
CRAFT = os.path.dirname(os.path.abspath(__file__)); SHOP = os.path.dirname(CRAFT); ROOT = os.path.dirname(SHOP)
NAME = os.environ.get('WORKSHOP_WORLD', ''); PART = os.environ.get('WORKSHOP_PLACE', '')
HOME = os.path.join(SHOP, NAME)                                                                     # the world's own code and scripts
WORLD = os.environ.get('WORKSHOP_OUT') or os.path.join(ROOT, 'out', 'worlds', NAME)                 # what's played
KEEP = os.environ.get('WORKSHOP_KEEP') or os.path.join(ROOT, 'out', 'workshop', NAME or '_')        # what needn't be worked out twice; can be deleted
os.makedirs(KEEP, exist_ok=True)
def src(*names):
    """the code in these files, craft's or the world's: what's kept is made again when it changes"""
    return b''.join(open(next(p for p in (os.path.join(CRAFT, n), os.path.join(HOME, n)) if os.path.exists(p)), 'rb').read() for n in names)
