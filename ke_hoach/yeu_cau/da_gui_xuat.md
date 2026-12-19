# Miền DA gửi miền XUẤT

## 2026-12-10 — số xương/đỉnh của da mặc định và đường xuất VRM/GLB

**Da mặc định (đã chốt):** LBS + xương phụ cấu hình #14 (K_TRAN 0,10 · RONG 2 · SO_VONG 3 · nới vùng trộn mức 1).
Trên Antonia là 206 xương = 54 xương gốc + 24 xoắn + phần sửa (96 sửa + 32 vành). Cắt **k = 6 xương/đỉnh**
(`xuong_da::cat_k::K_MAC_DINH`). Chi tiết: `xuong/crates/xuong-da/SO_SANH_DA.md`.

**Vấn đề:** VRM chỉ nhận 4 xương/đỉnh. Số đã kiểm (biên bản `DA-1.7.toml`), đo trên cấu hình V1, CHƯA đo lại trên #14:

| k | lệch LBS lớn nhất |
|---|---|
| 6 | 0,179 mm |
| 5 | 0,833 mm |
| 4 | 2,588 mm (w bỏ 28,06 %) |

**Hai lựa chọn cho miền XUẤT (miền DA không quyết thay; cần miền XUẤT hoặc người dùng chọn):**
1. Xuất VRM, cắt tiếp về 4: chấp nhận lệch khoảng 2,6 mm. Dùng đúng `xuong_da::cat_k` với k = 4 của miền DA, không tự cắt kiểu khác.
2. Xuất GLB thường với 6 xương/đỉnh (hai bộ `JOINTS_0/1`, `WEIGHTS_0/1`).

**Lưu ý:** mục 7 của `02_da.md` còn ghi XUẤT mặc định k = 8 (và `cat_k` cho k = 4). Cần chọn lại cho khớp k = 6.

**Xương phụ không phải xương VRM chuẩn** (không có tên VRM humanoid, có cha riêng; xương vành mới không thuộc V1):
- Danh sách và cha: crate `xuong-phu`, hàm `xuong_phu::cau_hinh::them_mac_dinh(nv)`.
- Phải nướng vào chuyển động bằng `xuong_phu::kieu::nuong` như các xương phụ khác.
- Cần tái lập cấu hình cũ (174 xương): `CauHinhPhu::V1` (= `chuoi::them_chuoi(nv, &ba_loai())` từng bit).
