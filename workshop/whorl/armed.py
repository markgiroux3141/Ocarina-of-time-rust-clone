"""A second copy of the Whorl in which Link has the slingshot from the start, to try a part of it by itself: python workshop/whorl/armed.py, then
scripts\\run\\world.bat whorl_armed --spawn tenant"""
import json, os, shutil
W = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), 'out', 'worlds'); A, B = os.path.join(W, 'whorl'), os.path.join(W, 'whorl_armed')
shutil.copytree(A, B, dirs_exist_ok=True); f = os.path.join(B, 'project.json'); q = json.load(open(f)); q['name'] = 'The Whorl, with the slingshot'; q['start']['has'] = sorted({*q['start']['has'], 'slingshot'}); json.dump(q, open(f, 'w'), indent=1); print('made', B)
