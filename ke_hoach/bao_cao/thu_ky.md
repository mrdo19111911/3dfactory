# Thư ký checklist — 2026-12-10 14:10

Công cụ sinh đã chép vào `ke_hoach/cong_cu/` (muc.txt, dot.py, viet.py, dedupe.py + cap_nhat.py, ngoai_bang.md, README.md).
Thử: với `muc.txt` cũ, bản mới sinh ra CHECKLIST giống hệt bản cũ, chỉ thêm dòng "Cập nhật lần cuối", bảng đếm và mục 6.

## Số đếm theo trạng thái (342 dòng, 332 mục còn hiệu lực)
| xong | xong (chờ kiểm) | đang | chưa | chặn | trượt | bỏ |
|---|---|---|---|---|---|---|
| 6 | 13 | 28 | 285 | 0 | 0 | 10 |

Lượt 2 (14:11, theo tin phiên điều phối): `đang` KIEM-2.2, XUAT-1.1–1.4, XUAT-2.1, XUAT-4.1, KIEM-1.2, KIEM-1.5, DA-2.1, DA-3.1,
MAT-0.1, MAT-0.2; `xong (chờ kiểm)` DA-1.1 (6 test, lời tác giả), MAT-0.3, LOI-3.1 (`xuong-vang` 13 test + 2 doctest, lời tác giả).
`xuong/kiem/bien_ban/` vẫn chưa có → không mục nào lên `xong` theo biên bản. Ngoài bảng: trục khuỷu Python = trượt, đang sửa
(`bao_cao/kiem_truc_khuyu.md`); người dùng chấp nhận `zip` 9.9. Mâu thuẫn số 6 dưới đây đã rõ: khung XUAT/KIEM là của subchat Xuất–kiểm.

## Đã đổi
| ID | cũ → mới | bằng chứng |
|---|---|---|
| XEM-0.1, XEM-0.2, XEM-0.3, GD-0.1, GD-0.2 | xong → xong (thêm ghi chú lỗi còn mở + đường dẫn báo cáo kiểm) | `bao_cao/kiem_xuong_xem.md` (kiểm độc lập, mọi lời khai ĐÚNG); tôi tự chạy `cargo test -p xuong-xem`: 46 qua, 2 bỏ qua, 0 trượt |
| LOI-0.1 | chưa → xong (chờ kiểm) | `xuong/Cargo.toml` có `members = ["crates/*"]` |
| LOI-1.1, LOI-1.7, LOI-1.8 | chưa → xong (chờ kiểm) | lời tác giả `bao_cao/loi_interface.md` (interface + thân giả; TenVrm/KhopDinh/vật liệu/lò xo viết thật + test; trait object-safe có test `Box<dyn>`) |
| LOI-1.3 | chưa → đang | loi_interface.md: `moi` + 6 ca xong, còn đo tốc độ `vi_tri` |
| LOI-3.1, NGUON-2.1 | chưa → đang | crate `xuong-vang` đã có code; `xuong-nguon` mới là khung rỗng |
| NGUON-6.1, NGUON-6.2, DA-0.2, DA-0.3, DONG-0.1, MAT-0.3 | chưa → đang | đợt đầu của miền, subchat đang chạy (phiên điều phối) |
| TOC-0.1, TOC-0.2, TOC-0.3, VAI-0.1, VAI-0.2 | chưa → đang | đợt đầu (đợt A) của Tóc–quần áo |
| XEM-1.0, XEM-1.1, GD-1.0 | chưa → đang | đợt 0 của file 06 |
| XUAT-*, KIEM-* | giữ chưa | subchat Xuất–kiểm CHƯA mở |

Chỉ thêm ghi chú (không đổi trạng thái): NGUON-1.2, GHEP-0.3, DA-2.7, XEM-1.0, XUAT-8.1 (xem mâu thuẫn dưới).
Phần Python không có ID (đi bộ đáp gót = xong; trục khuỷu = xong (chờ kiểm), đang kiểm; xương phụ 174 xương = xong (chờ kiểm),
giao Da kiểm) ghi ở mục "6. Ghi chú ngoài bảng" cuối CHECKLIST.

## Mâu thuẫn tìm thấy
1. Trước khi sửa, NGUON-1.1 "xong (chờ kiểm)" mà phụ thuộc LOI-0.1 còn "chưa" (`dot.py` báo "thu tu sai"). Đã hết sau khi LOI-0.1 đổi.
2. NGUON-1.2 tiêu chuẩn "antonia_d 43 khoá", nhưng file thật có 41 khoá (loi_interface.md).
3. XEM-1.0 và XUAT-8.1 vẫn ghi crate `xuong-doc-glb`, trái quyết định đã chốt trong `00_subchat.md` (đọc GLB thuộc `xuong-glb`).
4. GHEP-0.3 "xong (chờ kiểm)" nhưng `vang/CHOT_PYTHON.md` còn 12 file `bo_xuong/_phu_*` ở trạng thái "CHỐT SAU (đang sửa)",
   lại giao việc chốt lại cho DA-0.1 — mục này đã bỏ (gộp vào GHEP-0.3). Xương phụ vừa viết lại → md5 phải chốt lại.
5. DA-2.7 tiêu chuẩn "110 xương", nhưng bản Python mới có 174 xương (luật vòng × múi).
6. Đã có khung crate của miền chưa mở: `xuong-glb`, `xuong-xuat`, `xuong-vrm`, `xuong-kiem-vrm`, `xuong-xuat-web`, `xuong-kiem`,
   `xuong-anh` (tạo 14:04, 2–3 file, rỗng) và `xuong-do-da` (DA-3.1). Không có báo cáo ai tạo → giữ "chưa"; nên hỏi miền LÕI.
7. Chưa có thư mục `xuong/kiem/bien_ban/` → luật cổng đợt (biên bản `<ID>.toml` = "dat") chưa dùng được; các mục "xong" dựa trên báo cáo .md.
8. Không có `bao_cao/loi_nguon.md`; LÕI chỉ có `loi_interface.md`, không có bảng `ID | trạng thái | lệnh kiểm | …` như `00_subchat.md` yêu cầu.
9. `crates/xuong-xem/tests/kiem_doc_lap.rs` dài 367 dòng, vượt trần 300 (người kiểm đã tự ghi).
10. Số đợt dồn lên khi mục xong (LOI-1.1 xong → đợt cũ 1 thành đợt 0). Chữ "cổng riêng" trước đây gắn theo SỐ đợt nên sẽ lệch;
    đã đổi sang gắn theo mục neo trong `viet.py` (với dữ liệu cũ vẫn ra đúng chữ cũ).

## Gọi
`python ke_hoach/cong_cu/cap_nhat.py "ID=trạng thái" ... [--ghi-chu ID=...] [--bao-cao ID=đường/dẫn.md] [--thu]`
