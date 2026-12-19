"""Luật "bộ mới hoàn toàn" của KIEM-3.1 (đóng N4/N4b vòng 6): khi [anh] không khớp cặp neo nào (0 cặp tên+sha256 trong duyet_neo)
thì DUYET.toml được coi là kết quả của một lần `--duyet` mới (12 BMP mới, lời duyệt mới) và phải SẠCH dấu vết của bộ dự án:
 (1) không lời/nguồn duyệt nào (nguoi_duyet, loi_duyet, nguon_loi_duyet; mức đầu, [[duyet_them]], [[duyet_thay]]) trùng nguyên văn duyet_neo.NEO_LOI;
 (2) anh_lan_dau không chứa ảnh của ca đã thay (nguoi_nghi_*) và không đúng bằng 9 tên bộ neo;
 (3) [[duyet_thay]] không bỏ ảnh nguoi_nghi_* hay ảnh mang sha256 của bộ neo.
Nhờ đó chỉ thay 12 PNG + 12 sha mà giữ bảng duyệt thật thì bị bắt. GIỚI HẠN: giả cả tệp DUYET.toml (lời mới) + 12 ảnh = duyệt lại cả bộ, không chặn được bằng mã."""
import duyet_neo

_TRUONG = ("nguoi_duyet", "loi_duyet", "nguon_loi_duyet")


def dau_vet_du_an(t):
    """Trả danh sách dấu vết của bộ dự án còn sót trong DUYET.toml `t` (rỗng = sạch)."""
    bang = [t] + list(t.get("duyet_them") or []) + list(t.get("duyet_thay") or [])
    ra = [f"{k} = {v.strip()!r}" for b in bang for k in _TRUONG if isinstance(v := b.get(k), str) and v.strip() in duyet_neo.NEO_LOI]
    dau = set(t.get("anh_lan_dau") or [])
    ra += [f"anh_lan_dau chứa ảnh ca đã thay {sorted(a for a in dau if a in duyet_neo.DA_THAY)}"] if dau & set(duyet_neo.DA_THAY) else []
    ra += ["anh_lan_dau đúng bằng 9 tên bộ neo"] if dau == set(duyet_neo.NEO) else []
    for d in t.get("duyet_thay") or []:
        ra += [f"duyet_thay bỏ ảnh {b['anh']} của bộ neo" for b in d["bo"] if b["anh"] in duyet_neo.DA_THAY or b["sha256"] in duyet_neo.NEO.values()]
    return ra
