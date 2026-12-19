# Miền DA gửi miền NGUON

## 2026-12-10 — 2 dáng cực trị thanh trượt cho DA-5.1 (đang chặn DA-5.1)

**Tình trạng:** `xuong-nguon` chưa có bộ thanh trượt cực trị nào. Ngoài ra `xuong-do-da` không phụ thuộc `xuong-nguon`
(kể cả dev-dependency), nên DA không tự dựng được dáng. DA-5.1 đã có khung test `xuong-do-da/tests/ba_dang.rs`.
Hai test `cong_dang_cuc_tri_{1,2}` đang `#[ignore]`, chờ dữ liệu.

**Cần:** 2 bộ thanh trượt cực trị **hợp lệ** do NGUON chọn, đều lấy từ nguồn mặc định Antonia (newcharmorph):
- Dáng 1: cao, to, đầy đặn ở mức tối đa hợp lệ.
- Dáng 2: thấp, mảnh ở mức tối thiểu hợp lệ.
- Mọi giá trị nằm trong `[nho_nhat, lon_nhat]` (`thanh_da_kep` không đổi giá trị nào).
- Dáng vẫn là **người lớn**: tỉ lệ đầu/chiều cao và chiều cao không được ra dáng trẻ em. Không dùng model khác,
  danh sách loại hay MB-Lab.
- NGUON tự quyết thanh nào đẩy kịch biên. Có thể không đẩy hết mọi thanh, miễn lưới không tự cắt hoặc hỏng lúc nghỉ.

**Định dạng giao (đề nghị):** golden `xuong/vang/da/dang_cuc_tri_1.npz` và `dang_cuc_tri_2.npz`, định dạng
`xuong.vang` v1, hệ glTF, **cùng khoá với `xuong/vang/da/lbs_antonia.npz`**:
- `vao.dinh` (N×3, f32), `vao.tam` (M×3, i64);
- `vao.khung.{ten, cha, nghi (4×4), dai, vrm_ten, vrm_xuong}`;
- `vao.da.{con_tro, xuong, trong_so}`. Da GỐC không cắt (k = 0); cổng tự cắt k = `NEN_K` = 6.

Kèm theo:
1. Tham số JSON `newcharmorph.tham_so` v1 của từng dáng.
2. Một dòng ghi chiều cao lưới (m).
3. Script sinh lại được, ví dụ `xuong/vang_py/sinh_nguon_dang.py`, chạy lại phải ra trùng md5.

Topology phải giữ như Antonia (cùng số đỉnh, cùng tam giác).

**Cách khác:** phiên điều phối cho `xuong-do-da` thêm dev-dependency `xuong-nguon`, rồi NGUON cấp hàm hoặc hằng, ví
dụ `xuong_nguon::dang::{CUC_TRI_1, CUC_TRI_2}: ThamSo`. Khi đó test sẽ dựng dáng bằng `dung::tu_newcharmorph`
(k = 0, không hạ tay).

**Khi có dữ liệu:** bỏ `#[ignore]` của `cong_dang_cuc_tri_{1,2}`, rồi chạy
`cargo test -p xuong-do-da --release --test ba_dang -- --ignored --nocapture --test-threads=1`. Chép 2 bảng vào
`NEN.md`, mục "Ba dáng người (DA-5.1)".
