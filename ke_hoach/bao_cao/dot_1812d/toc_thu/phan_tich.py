"""Phân tích tệp chẩn đoán TOC_DIAG: gom theo kiểu tóc (khoảng nghỉ > 0,5 s), khung (cách > 0,5 ms),
khung đo (khoảng nghỉ sau khung lớn). In tổng loại xuyên (theo phần đẩy) ở khung đo và mọi khung."""
import re, sys, statistics as st

TEN = ["white", "duoi_ngua", "ngang_cam", "mai_ngang", "dai_thang", "dai_song", "bui_cao"]
LOAI = ["N", "Z0", "R", "Z", "H", "R_fix", "Z_fix", "H_fix", "-"]

def doc(p):
    ds = []
    for l in open(p):
        m = re.match(r"(\d+) (\d+) (\d+) \[([^\]]*)\] (\S+) (\S+) (\d+) (\d+) (\d+)(?: (\d+) (\d+) (\S+))?", l)
        if m:
            t, _, n, c, nha, dl, dd, gh, bs, n3, ng, md = m.groups()
            ds.append((int(t), int(n), [int(x) for x in c.split(",")], float(nha), float(dl), int(dd), int(gh), int(bs),
                       int(n3 or 0), int(ng or 0), float(md or 0)))
    ds.sort(key=lambda x: x[0])
    return ds

def khung(ds):
    kq, cur = [], None
    for x in ds:
        if cur is None or x[0] - cur["t"] > 500:
            cur = {"t": x[0], "c": [0] * 9, "nha": 0, "dl": 0, "dd": 0, "gh": 0, "bs": 0, "n3": 0, "ng": 0, "md": 0}
            kq.append(cur)
        cur["c"] = [a + b for a, b in zip(cur["c"], x[2])]
        cur["nha"] = max(cur["nha"], x[3]); cur["dl"] = max(cur["dl"], x[4])
        cur["dd"] += x[5]; cur["gh"] += x[6]; cur["bs"] += x[7]
        cur["n3"] += x[8]; cur["ng"] += x[9]; cur["md"] = max(cur["md"], x[10])
    return kq

def main(p):
    ks = khung(doc(p))
    kieu, cur = [], []
    for a, b in zip(ks, ks[1:] + [None]):
        cur.append(a)
        if b is None or b["t"] - a["t"] > 500_000:
            kieu.append(cur); cur = []
    print(f"{len(kieu)} kiểu tóc, khung mỗi kiểu: {[len(k) for k in kieu]}")
    tong = [0] * 9
    for ten, k in zip(TEN, kieu):
        gap = [b["t"] - a["t"] for a, b in zip(k, k[1:])]
        md = st.median(gap)
        do = [a for a, g in zip(k, gap) if g > md * 3 + 8000] + [k[-1]]
        c_do = [sum(f["c"][i] for f in do) for i in range(9)]
        c_all = [sum(f["c"][i] for f in k) for i in range(9)]
        tong = [a + b for a, b in zip(tong, c_do)]
        print(f"{ten:10} khung đo {len(do):2} | ĐO: " + " ".join(f"{LOAI[i]}={c_do[i]}" for i in range(8))
              + f" | MỌI KHUNG: " + " ".join(f"{LOAI[i]}={c_all[i]}" for i in range(8))
              + f" | nhả max {max(f['nha'] for f in k):.1f} |Δ| max {max(f['dl'] for f in k):.1f} đổi dấu {sum(f['dd'] for f in k)}"
              + f" nhả>3mm {sum(f['n3'] for f in k)} ngoại lệ T-A {sum(f['ng'] for f in k)} dời max {max(f['md'] for f in k):.1f}"
              + f" bỏ sâu {sum(f['bs'] for f in k)} giới hạn/khung {sum(f['gh'] for f in k)/len(k):.0f}")
    print("TỔNG khung đo: " + " ".join(f"{LOAI[i]}={tong[i]}" for i in range(8)))

main(sys.argv[1])
