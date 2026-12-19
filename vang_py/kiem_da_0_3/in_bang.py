"""Kiểm DA-0.3 việc 2: in số do_tong.json theo đúng cột bảng SOI_DA mục 1–2 để đối chiếu tay; kiểm do_soi_da_goc.json
là bản chép trung thực của so_do.json thô (S, S/sau, S/khuyu) nếu thư mục S còn."""
import hashlib, json  # noqa: E401
from pathlib import Path

DA = Path(__file__).resolve().parents[2] / "vang" / "da"
S = Path(r"C:\Users\Ryzen\AppData\Local\Temp\claude\s\778102701058\scratchpad\soi")
t = json.loads((DA / "do_tong.json").read_text(encoding="utf-8"))["tu_the"]
f = lambda v, n=3: "nan" if v is None else (f"{v:.{n}f}" if isinstance(v, float) else str(v))  # noqa: E731

print("MUC 1 (tat | bat): goc_trai V r_canh lat xuyen nep loi/lom")
for k, v in t.items():
    if "goc" not in v:
        continue
    L = [v.get(f"left_{b}") for b in ("tat", "bat")]
    print(k, f(v["goc"]["left"], 1), " | ".join(
        f"{f(x['V'])} {f(x['r_canh'],2)} {x['lat']} {x['xuyen']} {x['nep_gat_moi']} {f(x['loi_xa_nhat_mm'],1)}/{f(x['lom_nhat_mm'],1)}"
        for x in L))
print("MUC 2 (K4 | khong_phu): V lat bep gian xuyen_them")
for k, v in t.items():
    if "goc" in v:
        continue
    vv = next(iter(v["vung"].values()))
    for b, g, x, th in (("phu_K4", "gian_K4", "xuyen_K4", "them_K4"), ("khong_phu", "gian_khong_phu", "xuyen_khong_phu", "them_khong_phu")):
        print(k, b, f(vv[b]["V"]), v[g]["lat"], v[g]["bep_duoi_0.5"], v[g]["gian_tren_2"],
              v[x]["cap_moi"] - v[x]["cap_nghi"], "| nep", v[th]["nep_gat_moi"], "loi", f(v[th]["loi_xa_nhat_mm"], 1))

goc = json.loads((DA / "do_soi_da_goc.json").read_text(encoding="utf-8"))
if S.exists():
    for khoa, p in (("khuyu", S / "khuyu" / "so_do.json"), ("khop_lan2", S / "sau" / "so_do.json"), ("khop_lan1", S / "so_do.json")):
        tho = json.loads(p.read_text(encoding="utf-8"))["tu_the"]
        md5 = hashlib.md5(p.read_bytes()).hexdigest()
        g = goc[khoa]
        sai = [k for k in tho if k in g and json.dumps(tho[k], sort_keys=True) != json.dumps(
            {a: b for a, b in g[k].items() if a in tho[k]}, sort_keys=True)]
        thieu = [k for k in tho if k not in g]
        print(f"chep {khoa}: {len(tho)} tu the tho, khac {sai}, thieu {thieu}, md5 {md5[:8]}")
else:
    print("S khong con: khong kiem duoc ban chep")
