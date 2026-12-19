# Miền VAI gửi miền XUẤT: bộ đọc GLB cài trait `DocGlb`

## 2026-12-10 — cần `xuong-glb` (XUAT-8.x) đọc GLB thành `BoDo`

`xuong-vai` KHÔNG phụ thuộc `xuong-glb`. Ứng dụng cài trait dưới đây bằng `xuong-glb` rồi đưa vào
`nap_kho::KhoThuMuc::mo(goc, Box<dyn DocGlb>)`. Chữ ký chép từ `crates/xuong-vai/src/kieu.rs`:

```rust
pub trait DocGlb {
    fn doc(&self, duong: &Path) -> Result<BoDo, String>;
}
pub struct BoDo { pub ten: String, pub nguon: String, pub manh: Vec<Manh>,
                  pub vat_lieu: Vec<MoTaVatLieu>, pub anh: Vec<Anh> }
pub struct Manh { pub ten: String, pub dinh: Vec<Vec3>, pub tam: Vec<[u32; 3]>,
                  pub uv: Vec<Vec2>,            // mỗi đỉnh, glTF (v xuống); rỗng = không có
                  pub vat_lieu: Option<u32>,    // chỉ số vào BoDo::vat_lieu; None = mặc định
                  pub loai: LoaiManh, pub lop: LopDo, pub da: Option<Da> }
```
(`MoTaVatLieu`, `Anh`, `Da`, `Vec2`, `Vec3` là kiểu của `xuong-kieu`.)

## Cần ở mỗi mảnh
- **Mỗi primitive TRIANGLES = một `Manh`**, tên `"<tên node>|<tên vật liệu>"` — đúng dạng khoá `manh`
  trong `quan_ao/_ket_qua.json`. `nap_kho::kiem_khop` so **số mảnh** và **tổng số tam giác** với json; lệch là lỗi.
- `dinh`: đã **nhân ma trận cảnh (world) của node** chứa mesh, hệ glTF, mét. Tam giác ngược chiều kim đồng hồ nhìn từ ngoài
  (ma trận có định thức âm → đảo chiều quấn).
- `tam`: chỉ số cục bộ của mảnh (không gộp đỉnh giữa các mảnh, không bỏ tam giác — để khớp số `tri`).
- `uv`: TEXCOORD_0 nếu có, không thì rỗng.
- `vat_lieu` + `BoDo::vat_lieu`: MoTaVatLieu đọc từ material glTF; `BoDo::anh`: ảnh texture (byte PNG/JPEG giữ nguyên).
- `da`: nếu mảnh có skin thì đưa trọng số (CSR); không có thì `None`. Kho `quan_ao/` hiện chủ yếu là lưới tĩnh.
- `loai`, `lop`: để mặc định (`nap_kho` cũng ghi đè về mặc định; phân loại là việc của `phan_loai_manh`).
- `ten`, `nguon` của `BoDo`: tuỳ ý (`nap_kho` gán lại).

## Chưa có chỗ trong kiểu hiện tại (cần XUẤT/VAI thống nhất)
- **Pháp tuyến** của file: `Manh` chưa có trường. Đề xuất: bỏ qua, VAI tự tính lại từ lưới.
- **Khung xương** của file: `BoDo` chưa có trường khung. Kho quần áo không cần; nếu XUẤT thấy cần
  (ví dụ 2 file tóc có xương) thì báo lại để thêm trường, không tự đổi `kieu.rs` của VAI.

## Yêu cầu chung
- **Thứ tự ổn định, lặp lại từng bit:** duyệt node theo thứ tự trong scene (cha trước con, con theo thứ tự mảng),
  primitive theo thứ tự trong mesh; cùng file → cùng `BoDo` từng bit. Không dùng HashMap theo thứ tự lặp.
- **Lỗi trả `Result::Err(String)`** nêu file + chỗ hỏng; không panic (áp dụng các luật của `xem_gui_xuat.md`:
  accessor thưa, count, trần kích thước).
- Primitive không phải TRIANGLES: bỏ qua nhưng phải khớp cách `_ket_qua.json` đếm (kho xuất từ Blender nên toàn tam giác).

## Cũng cần đọc được 2 file tóc (TOC-3.1)
- `models/white_hair_arraged_to_one_side_with_bones.glb`
- `models/voluminous_long_ponytail_with_bones.glb`

Chỉ đọc; giấy phép CC-BY-4.0, tác giả zHairezt (phải ghi công khi xuất/phân phối).
Đơn vị trong file không tin được: chỉ cần đọc đúng như file ghi (đã nhân ma trận node), `nguon_toc` tự căn theo hộp bao đầu.
`nguon_toc` hiện nhận `NhanVat` do `xuong-glb` đọc, không qua `DocGlb`.

## Test đề nghị (phía XUẤT)
- Đọc 2 lần cùng file → băm `bam_f32` bằng nhau.
- Với mọi bộ trong `_ket_qua.json` còn file trên đĩa: `kiem_khop` trả `Ok` (mục VAI-2.1 phụ thuộc).
