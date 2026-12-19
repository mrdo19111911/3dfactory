"""K6: luật code — số dòng mỗi file (< 200, trần 300) và độ dài hàm (< 100 dòng) của script tác giả + script kiểm."""
from __future__ import annotations

import ast
import json
from pathlib import Path

VP = Path(__file__).resolve().parent.parent
TEP = [VP / "sinh_da_phu.py"] + sorted(VP.glob("_sinh_da_phu_*.py")) + sorted(Path(__file__).parent.glob("*.py"))


def main():
    out = {}
    for p in TEP:
        src = p.read_text(encoding="utf-8")
        ham = [(n.name, n.end_lineno - n.lineno + 1) for n in ast.walk(ast.parse(src))
               if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))]
        dai = max(ham, key=lambda x: x[1]) if ham else ("", 0)
        out[str(p.relative_to(VP))] = {"dong": len(src.splitlines()), "ham_dai_nhat": dai}
    print(json.dumps(out, ensure_ascii=False, indent=1))
    print("OK" if all(v["dong"] < 200 and v["ham_dai_nhat"][1] < 100 for v in out.values()) else "LOI")


if __name__ == "__main__":
    main()
