"""Who's who among the objects."""
import importlib, os, sys
def modules(): d = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'designs'); return [importlib.import_module('objects.designs.' + m[:-3]) for m in sorted(os.listdir(d)) if m.endswith('.py') and m[0] != '_']
def find(n): return next((getattr(m, n) for m in modules() if getattr(getattr(m, n, None), '__module__', '') == m.__name__), None) or sys.exit(f'nothing called {n}')
def make(n):
    b = find(n)(); b.name = n; return b
