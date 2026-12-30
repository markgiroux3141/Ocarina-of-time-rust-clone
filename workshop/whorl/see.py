"""Pictures of the Whorl from its own copy of the game, so that other sessions can build theirs: python workshop/whorl/see.py OUT.png VIEW... (as workshop/look.py says)"""
import os, sys, shutil
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); src = open(os.path.join(sys.path[0], 'look.py'), encoding='utf8').read(); ROOT = os.path.dirname(sys.path[0]); mine = os.path.join(ROOT, 'out', 'workshop', 'whorl', 'game')
if not os.path.exists(os.path.join(mine, 'kit.exe')): os.makedirs(mine, exist_ok=True); shutil.copy2(os.path.join(ROOT, 'target', 'game26', 'release', 'kit.exe'), mine)
src = src.replace("kit = os.path.join(ROOT, 'target', env['TARGET_NAME'], 'release', 'kit.exe')", f"kit = {os.path.join(mine, 'kit.exe')!r}").replace("keep = os.path.join(ROOT, 'out', 'workshop', 'look')", f"keep = {os.path.join(mine, 'look')!r}")
assert mine in src.replace('\\\\', '\\'); sys.argv.insert(1, 'whorl/whorl'); exec(compile(src.replace('__file__', repr(os.path.join(sys.path[0], 'look.py'))), 'look.py', 'exec'))
