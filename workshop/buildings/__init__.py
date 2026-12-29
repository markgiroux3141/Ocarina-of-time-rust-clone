import os, sys
_S = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path[:0] = [p for p in (_S, os.path.join(_S, 'craft')) if p not in sys.path]      # craft's modules call each other by their bare names
