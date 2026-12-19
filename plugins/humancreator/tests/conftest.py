"""Cho test import được module của plugin (`chay`, `hc_*`) và gói `newcharmorph`, `nguoi3d` ở gốc dự án."""
import os
import sys

_PLUGIN = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
_GOC = os.environ.get("SP4_GOC") or os.path.dirname(os.path.dirname(os.path.dirname(_PLUGIN)))
for _d in (_GOC, _PLUGIN):
    if _d not in sys.path:
        sys.path.insert(0, _d)
