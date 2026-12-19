"""Vòng 2: bảng trước (bo_xuong thật) | sau (bản kiểm v2), đánh dấu ô XẤU ĐI. Đọc so_do.json, vai.json, di_bo.json."""
import json
import os
import sys

GOC = r"D:\single-person-v4\xuong\_thu\da\kiem_phu_v2"
COT = [("V", "V"), ("loiR", "gồ"), ("lat", "lật"), ("xuyen", "xuyên"), ("gian2", "giãn2"), ("bep05", "bẹp"),
       ("doi_xung_mm", "gương")]


def xau(c, a, b):
    if c == "V":
        return abs(b - 1) > abs(a - 1) + 0.005
    if c in ("loiR", "doi_xung_mm"):
        return b > a + 0.5 if c == "loiR" else b > a + 0.01
    return b > a


def dong(ten, a, b):
    o = []
    for c, nhan in COT:
        x, y = a[c], b[c]
        f = "{:.3f}" if c == "V" else ("{:.2f}" if c == "doi_xung_mm" else ("{:.1f}" if c == "loiR" else "{}"))
        o.append(f"{f.format(x)}→{f.format(y)}{' **XẤU**' if xau(c, x, y) else ''}")
    return f"| {ten} | " + " | ".join(o) + " |"


def main():
    T = {d: json.load(open(os.path.join(GOC, d, "so_do.json"), encoding="utf-8")) for d in ("truoc", "sau")}
    Vv = {d: json.load(open(os.path.join(GOC, d, "vai.json"), encoding="utf-8")) for d in ("truoc", "sau")}
    print("| tư thế · bên · k | " + " | ".join(n for _, n in COT) + " |\n|" + "---|" * (len(COT) + 1))
    for k in (4, 0):
        for ten in T["truoc"]["tu_the"]:
            for ben in ("", "_R"):
                a, b = T["truoc"]["tu_the"][ten][f"moi_k{k}{ben}"], T["sau"]["tu_the"][ten][f"moi_k{k}{ben}"]
                print(dong(f"{ten} {'P' if ben else 'T'} k{k}", a, b))
        for ten in Vv["truoc"]:
            for ben in ("", "_R"):
                a, b = Vv["truoc"][ten][f"moi_k{k}{ben}"], Vv["sau"][ten][f"moi_k{k}{ben}"]
                print(dong(f"{ten} {'P' if ben else 'T'} k{k}", a, b))
    for d in ("truoc", "sau"):
        di = json.load(open(os.path.join(GOC, d, "di_bo.json"), encoding="utf-8"))
        for k in (0, 4):
            print(d, f"đi bộ k{k} lật T/P (min–max mỗi khung): moi", min(di[f"moi_k{k}"]["L"]), max(di[f"moi_k{k}"]["L"]),
                  "/", min(di[f"moi_k{k}"]["R"]), max(di[f"moi_k{k}"]["R"]), "| lbs", min(di[f"lbs_k{k}"]["L"]),
                  max(di[f"lbs_k{k}"]["L"]), "/", min(di[f"lbs_k{k}"]["R"]), max(di[f"lbs_k{k}"]["R"]))
        lu = json.load(open(os.path.join(GOC, d, "luat.json"), encoding="utf-8"))
        print(d, "luật:", lu["so_xuong"], lu["tat_dinh"]["trung_bit"], [round(x, 2) for x in lu["giay_them_sua_khop"]],
              "nghỉ moi k0/k4", lu["nghi_moi_k0_lech_m"], lu["nghi_moi_k4_lech_m"])


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
