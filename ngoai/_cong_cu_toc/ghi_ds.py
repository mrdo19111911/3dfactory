"""Ghi DANH_SACH.md + danh_sach.tsv tu danh sach dong (dict) do chuyen_loat.py gom."""
import hashlib
import os
import re


def sha(duong):
    return hashlib.sha256(open(duong, "rb").read()).hexdigest()


def tac_gia_giay_phep(gioi_thieu):
    """gioi_thieu: list dong '#' da bo dau '#'. Tra (tac_gia, giay_phep) - nguyen van, khong suy dien them."""
    def lay(kw):
        for s in gioi_thieu:
            m = re.match(r"%s\s*:?\s*(.*)$" % kw, s, re.I)
            if m:
                return m.group(1)
    tg = lay("author") or "; ".join(s for s in gioi_thieu if s.lower().startswith("copyright")) or (gioi_thieu[0] if gioi_thieu else "")
    gp = lay("license") or next((s for s in gioi_thieu if "cc0" in s.lower() or "licen" in s.lower()), "")
    return tg, gp


def ghi(thu_muc, dong):
    """dong: list dict (id, goi, ten_goc, obj, tac_gia, giay_phep, alpha, nguyen_byte, anh, dinh, tam_giac, byte, sha, anh_nho)."""
    md = ["# Danh sach GLB toc (sinh boi chuyen_loat.py; duyet moi thu muc co .obj + .mhmat)", "",
          "| id | goi | obj | tac gia | giay phep (nguyen van) | alpha (DAC = OPAQUE) | anh nhung | anh goc -> nhung | dinh | tam giac | GLB | SHA-256 | anh nho |",
          "|-|-|-|-|-|-|-|-|-|-|-|-|-|"]
    tsv = ["\t".join("id tep_glb ten_goc goi tac_gia giay_phep tam_giac alpha anh_nho".split())]
    for r in dong:
        md.append("| %s | %s | %s | %s | %s | %s | %s | %s | %d | %d%s | %d B | %s | %s |" % (
            r["id"], r["goi"], r["obj"], r["tac_gia"], r["giay_phep"], "co" if r["alpha"] else "DAC",
            "nguyen byte" if r["nguyen_byte"] else "da chuan hoa", r["anh"], r["dinh"], r["tam_giac"],
            " (nang)" if r["tam_giac"] >= 90000 else "", r["byte"], r["sha"], "co" if r["anh_nho"] else "khong"))
        tsv.append("\t".join(str(x).replace("\t", " ") for x in (
            r["id"], r["id"] + ".glb", r["ten_goc"], r["goi"], r["tac_gia"], r["giay_phep"], r["tam_giac"],
            int(r["alpha"]), int(r["anh_nho"]))))
    for ten, nd in (("DANH_SACH.md", md), ("danh_sach.tsv", tsv)):
        open(os.path.join(thu_muc, ten), "w", encoding="utf-8", newline="\n").write("\n".join(nd) + "\n")
