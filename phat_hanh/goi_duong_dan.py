"""Làm sạch đường dẫn máy làm việc khỏi BẢN SAO văn bản đưa vào gói (XUAT-7.2). Tệp nguồn trong cây xuong/ KHÔNG bị sửa
(plugin.toml cần đường dẫn tuyệt đối mặc định để chạy trên máy này). Gói chỉ nhận bản sao đã thay bằng chỗ giữ chỗ trung tính;
người dùng gói tự đặt biến môi trường hoặc sửa tay.
Bộ QUÉT đường dẫn máy (cổng) nằm ở kiem/phu_zip.py."""
import re

GIU_CHO_MA_NGUON = "<thư mục mã nguồn plugin>"
GIU_CHO_GOC = "<thư mục gốc dự án>"
GIU_CHO_MAU = "<mẫu người thật, không kèm trong gói>"
# `${env:TEN|mặc định}`: nếu mặc định là đường dẫn tuyệt đối thì thay bằng chỗ giữ chỗ theo tên biến.
_ENV = re.compile(r"(\$\{env:(\w+)\|)([^}]*)(\})")
_TUYET_DOI = re.compile(r"^(?:[A-Za-z]:[\\/]|/)")
_NGUOI_K8 = re.compile(r"(?:vang[\\/]xuat[\\/])?nguoi_k8(?:\.\w+)?")

DONG_DAU_NGUON = ("> Tài liệu này dành cho người CÓ MÃ NGUỒN (cần cargo/python, lệnh gọi `target\\release\\...`). "
                  "Người dùng gói zip đọc `HUONG_DAN_GOI.md`.\n\n")
GHI_CHU_TOML = ("# Bản trong gói: đường dẫn mặc định của máy làm việc đã thay bằng chỗ giữ chỗ <...>.\n"
                "# Đặt biến môi trường (XUONG_SRC, SP4_GOC) hoặc tự sửa dòng có <...> trước khi dùng plugin này.\n")
GHI_CHU_MD = ("\n> Trong gói: đường dẫn mặc định trong ví dụ đã thay bằng chỗ giữ chỗ `<...>`; "
              "người dùng tự đặt biến `XUONG_SRC` hoặc sửa cho đúng máy mình.\n")


def _thay_env(m):
    mac_dinh = m[3]
    if not _TUYET_DOI.match(mac_dinh):
        return m[0]
    giu = GIU_CHO_MA_NGUON if m[2] == "XUONG_SRC" else GIU_CHO_GOC
    return f"{m[1]}{giu}{m[4]}"


def lam_sach(ten, noi_dung, bo_nguoi_k8=False):
    """Trả văn bản đã thay đường dẫn máy bằng chỗ giữ chỗ (chỉ ghi chú thêm khi thật sự có đổi). `ten` là tên đích trong gói."""
    moi = _ENV.sub(_thay_env, noi_dung)
    moi = re.sub(r"[A-Za-z]:[\\/]+Users[\\/]+[^\\/\s\"']+", "<thư mục người dùng>", moi)
    moi = re.sub(r"[A-Za-z]:[\\/]+single-person-v4", GIU_CHO_GOC, moi, flags=re.IGNORECASE)
    doi_duong = moi != noi_dung
    if bo_nguoi_k8:
        moi = _NGUOI_K8.sub(GIU_CHO_MAU, moi)
    if doi_duong and ten.endswith(".toml"):
        moi = GHI_CHU_TOML + moi
    elif doi_duong and ten.endswith(".md"):
        moi += GHI_CHU_MD
    return moi
