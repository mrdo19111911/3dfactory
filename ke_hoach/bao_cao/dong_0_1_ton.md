# DONG-0.1 còn tồn — hiện trạng 2026-12-12 (chỉ đọc, không sửa gì)

## Lý do trượt (nguyên văn)
Lệnh: `cargo run -q -p xuong-kiem --offline -- cong --mien dong --muc DONG-0.1 --goc .`
```
DONG-0.1 | dong | - | mã thoát 0 | TRƯỢT | 0.55
Tổng 1 cổng: 0 ĐẠT, 1 TRƯỢT, 0 BỎ QUA, 0 LỖI CHẠY
  DONG-0.1 [TRƯỢT]: mã thoát 1
```
Cổng chạy `python xuong/vang_py/sinh_dong.py --kiem` (cwd gốc dự án) và đọc mã thoát. Mã 1 = còn npz CŨ.
Chạy tay: kết thúc bằng `8/27 npz MOI`.

## Hiện trạng chính xác
- Thư mục `xuong/vang/dong/` nay có **27 npz** (không còn 21): 21 npz gốc + 2 `thu_bien_do_h0_*_moi` (sinh 2026-12-11 16:38) + 4 `bvh_*` (sinh 2026-12-11 15:43, Blender). Ngoài ra 4 file `.bvh`, `KHOA.md`, `KHOA_BVH.md`, `bvh_sinh.log`.
- **MỚI (8):** buoc, chan, ik_hai_doan, khung_gia, tay, xoay, thu_bien_do_h0_ngon_moi, thu_bien_do_h0_thieu_moi.
- **CŨ (19):**
  - 13 file `*_chot_sau` (sinh 12-10 14:16, trước khi `_dong_khop/_thu/_di` đổi lúc 14:52): khop, vai, di_bo_tung_buoc, di_bo_p1/p2/p3 × (tai_cho, tien), di_bo_h1_ngon, di_bo_h0_thieu, thu_bien_do_h0_ngon, thu_bien_do_h0_thieu.
  - 2 file `tho_h0_ngon`, `tho_h0_thieu`: chỉ cũ băm `dong_tac.py` (dữ liệu vẫn trùng bit theo biên bản).
  - 4 file `bvh_nguoi_yxz/zxy`, `bvh_nho_xyz`, `bvh_zlen_zyx` (MỚI TỪ SAU biên bản DONG-0.1): `--kiem` báo "băm khác" cho cả 11 file nguồn bo_xuong lẫn 3 file sinh BVH. Chưa tìm ra lý do (nghi: `--kiem` so các npz BVH với danh sách nguồn của nhóm Python, trong khi chúng ghi băm của `.bvh` + 2 script sinh). Cần người viết `_sinh_dong_kiem.py` xem; không phải việc của pytest.
- Biên bản `DONG-0.1.toml` nói "6/21 MOI" (đúng lúc 12-10). Hiện là 8/27. Con số 6 cũ nay không còn khớp; `ket_luan = "dat"` giữ nguyên theo yêu cầu.
- md5 4 file nguồn Python HIỆN TẠI = số ghi trong `dong.md` (cả 4 khớp):
  `_dong_khop.py` b0c0f3ec6c7283996b29c52ffb33b37a, `_dong_thu.py` 4e5f12b8e5e27f159fc5854d3a5c7022,
  `_dong_di.py` e3878f7cc5272de05f45ee6723f66115, `dong_tac.py` d7667529b9812d2cbc7296ee1b1b8001.
  mtime: 3 file `_dong_*` 12-10 14:52:13, `dong_tac.py` 12-10 14:22:17, `test_dong_khuyu.py` 12-10 14:52:29. Không đổi từ đó.
- pytest `bo_xuong/tests/test_dong_khuyu.py::test_that_da_khuyu_va_khoang_ho_tay_hong`: **ĐỎ** (chạy lại 10,6 s).
  `assert ho > 0.005, ho` → `AssertionError: -0.002482820029341351` (dòng 94): cẳng tay/bàn tay chạm hỏng/đùi ~2,5 mm (khoảng cách có dấu < 0).
  `assert lat == 0` (đoạn trước, tam giác lật) đã qua.

## Ai chặn
- Chặn trực tiếp: **bo_xuong (Python)**: sửa hình học/mã khuỷu hay lưới thân để khoảng hở tay–hông ≥ 5 mm, hoặc đổi ngưỡng test. Mã này thuộc miền khác (miền LOI/GHEP sở hữu `bo_xuong`; DONG không sửa). Theo kế hoạch `03_chuyen_dong.md` DONG-0.1: "`pytest bo_xuong/tests` xanh trước khi sinh".
- Lệnh sinh golden (`sinh_dong.py`) thuộc DONG nhưng KHÔNG nên chạy khi pytest đỏ (mất ý nghĩa "bản đã chốt").
- Hệ quả: DONG-1.2 (golden chính thức) còn `#[ignore]` (4 test), 1.3/2.2 phải chạy lại so golden khi sinh lại.

## Các bước để cổng xanh
1. (miền sở hữu `bo_xuong`) Làm test trên xanh: sửa mã/dữ liệu hoặc quyết định đổi ngưỡng 0,005 m. Giữ md5 mới của 4 file nguồn.
2. Chạy `python -m pytest -q -p no:cacheprovider bo_xuong/tests` toàn bộ → xanh.
3. Cập nhật md5 mới vào `dong.md`, `khop.rs` (đầu file) và `03_chuyen_dong.md` DONG-1.2 nếu `_dong_khop.py` đổi (port lại Rust nếu đổi).
4. Sinh golden ra FILE MỚI (xem dưới), so bit với bản cũ, rồi mới thay thế do người có quyền.
5. `--kiem` ra "MOI" cho mọi npz; riêng 4 npz `bvh_*` phải giải quyết lý do CŨ (xem trên) hoặc loại khỏi so băm.
6. Bỏ 4 `#[ignore]` của DONG-1.2; chạy lại cổng DONG-0.1 và 1.2.

## DONG tự làm được ngay
- Chưa làm được phần sinh (pytest đỏ). Làm được: sửa chữ trong biên bản/kế hoạch cho khớp 8/27; điều tra 4 npz bvh vì sao CŨ (đọc `xuong/vang_py/_sinh_dong_kiem.py`).
- Đề xuất cho SAU KHI pytest xanh (ĐỪNG chạy bây giờ), sinh ra thư mục mới, không đè:
  `XUONG_VANG=<thu_muc_moi> python xuong/vang_py/sinh_dong.py --chi chot_sau` rồi `--chi tho` (cwd `D:\single-person-v4`; env `OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 SP4_GOC=D:\single-person-v4`; biến `XUONG_VANG` là cách biên bản kiểm dùng cho thư mục tạm).
  Sau đó so bit từng mảng với bản cũ cho 8 ca không `chot_sau` (phải trùng 100%), rồi người dùng/điều phối quyết đổi tên bỏ hậu tố `_chot_sau`.

## Kiểm độc lập 2026-12-12 — vì sao 4 npz `bvh_*` báo "băm khác" (đã tìm ra; không sinh lại gì)
Chạy lại `sinh_dong.py --kiem`: vẫn `8/27 npz MOI` (khớp). Nguyên nhân 4 npz `bvh_*` bị báo CŨ là LỖI CỦA `--kiem`, không phải dữ liệu cũ:
- `_mo_ta` của 4 npz này KHÔNG có `nhom` lẫn `phu_thuoc`; `tep_nguon` = [file `.bvh`, `sinh_dong_bvh.py`, `_sinh_dong_bvh_tep.py`].
- `vang_py/_sinh_dong_kiem.py::kiem_bam`: `dung = mt.get("phu_thuoc") or c.PHU_THUOC.get(mt.get("nhom"), hien)` → nhom None → mặc
  định = CẢ 11 file nguồn bo_xuong; các file này không có trong bản ghi (`ghi.get(t)` = None ≠ băm hiện tại) → cả 11 thành "CU".
- 3 file nguồn thật của chúng bị đưa vào `lech` CHỈ vì không nằm trong `hien` (không so băm) → in "băm khác bản ghi" sai.
- Người kiểm tự tính `chung.bam_tep` cho 3 file nguồn của từng npz: 12/12 TRÙNG băm đã ghi → 4 npz bvh_* thật ra MỚI. Số thật: 12/27 MỚI.
- Cách sửa (việc của người viết `_sinh_dong_kiem.py`, chưa sửa): npz không thuộc nhóm bo_xuong thì so băm đúng `tep_nguon` của nó
  (hoặc `sinh_dong_bvh` ghi `phu_thuoc` = 3 file của nó và `hien` gồm cả các file đó). Golden KHÔNG cần sinh lại vì lý do này.
