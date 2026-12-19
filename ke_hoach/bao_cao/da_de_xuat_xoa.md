# DA — danh sách file ĐỀ XUẤT xoá (2026-12-13)

Chỉ là đề xuất. Chưa xoá, chưa di chuyển file nào; người dùng tự quyết. Cỡ tính bằng byte (B) hoặc kB. Đường dẫn tính từ `D:\single-person-v4\xuong\`.
Cách kiểm "còn dùng": tìm tên file trong `crates/`, `vang_py/`, `kiem/`, `ke_hoach/cong_cu/`. Chưa chạy cargo.

## A. Bản sao lưu cạnh file (`*.truoc_*`) — đề xuất xoá

Đây là bản cũ của code/báo cáo trước đợt sửa DA-1.9 (da19). Hiện không file nào tham chiếu tên chúng.

| đường dẫn | cỡ | lý do |
|---|---|---|
| `crates/xuong-da/src/be_luong.rs.truoc_da19_2026-12-12` | 7,4 kB | bản trước DA-1.9 vòng 3; bản mới đã chạy |
| `crates/xuong-da/src/phap.rs.truoc_da19_2026-12-12` | 3,9 kB | như trên |
| `crates/xuong-da/src/song_song.rs.truoc_da19_2026-12-12` | 5,5 kB | như trên |
| `crates/xuong-da/tests/song_song.rs.truoc_da19_2026-12-12` | 7,6 kB | như trên |
| `crates/xuong-da/SO_SANH_DA.md.truoc_da19_2026-12-12` | 13,3 kB | bản báo cáo trước mục 12 (nội dung cũ đã nằm trong bản mới) |
| `ke_hoach/cong_cu/dong_bo.sh.truoc_bo_2026-12-12` | 0,7 kB | bản cũ của script đồng bộ (không riêng DA; chỉ kèm theo) |
| `kiem/bien_ban/DA-2.10.toml.truoc_vong_cuoi_2026-12-12` | 49,2 kB | bản biên bản trước vòng cuối. Số đo đã chép sang bản mới; nhưng đây là hồ sơ vòng trước, cân nhắc giữ nếu muốn lịch sử |
| `kiem/bien_ban/DA-4.2.toml.truoc_vong_cuoi_2026-12-12` | 32,8 kB | như trên |
| `kiem/bien_ban/DA-5.2.toml.truoc_vong_cuoi_2026-12-12` | 45,5 kB | như trên |

Bản `*.rs.txt` / `*.txt` của test đã dọn (hồ sơ code trước khi dọn, không biên dịch):

| đường dẫn | cỡ | lý do |
|---|---|---|
| `crates/xuong-do-da/tests/kiem_lat_mot_o.rs.truoc_don_2026-12-12.txt` | 10,9 kB | bản trước khi `#[ignore]` 2 test luật A |
| `crates/xuong-do-da/tests/kiem_nam_tay.rs.truoc_don_2026-12-12.txt` | 17,3 kB | bản trước khi biên dịch lại `kiem_nam_tay` |

## B. Sao lưu nền/code đo da trong `vang/da/` (`*_truoc_v6*.rs.txt`, `nen_o_k6_v6*.rs.txt`) — đề xuất xoá có chọn lọc

Chúng là bản chép code (`.rs.txt`, không biên dịch) của các lần đổi nền v6a..f. Không file nào được test/`include` tham chiếu.

| đường dẫn | cỡ | ghi chú |
|---|---|---|
| `vang/da/nen_o_k6_v6a.rs.txt`, `..._v6b.rs.txt`, `..._v6d.rs.txt` | ≈ 8,9 kB mỗi file | bản nền cũ, đã thay bằng v6/v6e |
| `vang/da/nen_o_rs_truoc_v6d.rs.txt`, `tam_cha_rs_truoc_v6d.rs.txt`, `cong_rs_truoc_v6d.rs.txt` | 10,1 · 5,4 · 11,9 kB | sao lưu trước v6d |
| `vang/da/nen_o_rs_truoc_v6e.rs.txt`, `cong_rs_truoc_v6e.rs.txt`, `kieu_rs_truoc_v6e.rs.txt`, `bao_cao_rs_truoc_v6e.rs.txt`, `vung_ke_rs_truoc_v6e.rs.txt` | 10,8 · 12,3 · 6,6 · 7,8 · 4,0 kB | sao lưu trước v6e (nay thay bằng bản đã rút gốc trỏ) |
| `vang/da/nen_o_k6_v6e.rs.txt` | 8,9 kB | KHÔNG đề xuất (xem mục "KHÔNG nên xoá") |
| `vang/da/nen_o_k6_v6f.rs.txt`, `*_truoc_v6f.rs.txt` (nen_o, cong, kieu, bao_cao, vung_ke, tests_cong) | 8,9 · 11,8 · 13,1 · 6,8 · 8,1 · 6,2 · 8,3 kB | trạng thái TRƯỚC khi rút gốc trỏ; chỉ giữ nếu sau này muốn thử lại hướng "thước gốc trỏ" (có ghi trong `da_nen_v6e.md`). `bao_cao_rs_truoc_v6f.rs.txt` đã từng dùng để khôi phục `bao_cao.rs` — giữ cho tới khi người dùng chắc không cần |

Golden số (npz/tsv/json) của nền cũ, không ai tham chiếu (đã grep):
- `vang/da/nen_antonia_phu18_k6_v6a.npz` (+ `_rust.tsv`), `nen_tong_k6_v6a.json`, `nen_tong_k6_v6b.json`, `nen_tong_k6_v6d.json`: không tham chiếu.
- `vang/da/nen_antonia_phu18_k6_v6d.npz` (+ `_rust.tsv`): không tham chiếu.
- `vang/da/nen_antonia_phu18_k6_v6f.npz` (+ `_rust.tsv`), `nen_tong_k6_v6f.json`: không tham chiếu; là trạng thái trước khi rút (như trên).
- `nen_antonia_phu18_k6_v6.npz`, `nen_tong_k6_v6.json` là nền hiện tại: KHÔNG xoá.

**Còn dùng, KHÔNG đề xuất xoá:** `nen_antonia_phu18_k6_v6b.npz` (test `crates/xuong-do-da/tests/tam_cha.rs` đọc), `nen_antonia_phu14_k6_v5.npz` (`nen_o_k6_v5.rs`, `chot_da.rs`), `nen_antonia_phu_k6_v4.npz` (`kiem_da_3_15_v3.rs`), `nen_antonia_phu_k6.npz`, `nen_antonia_phu_k0.npz`, `nen_antonia_lbs_k0*.npz`, `nen_tong_k6_v4.json`, `nen_tong_k6_v5.json`, `nen_tong_k6.json`, `nen_tong.json`, `nen_tong_k6_v6c.json` (`_sinh_da_do_nen_v6.py`).
Chưa kiểm hết từng file `do_*.npz`, `lbs_antonia_*.npz`, `phu_*`: đừng xoá hàng loạt theo mẫu tên.

Bản chép `.json` cũ: `vang/da/do_soi_da_goc_cu_2026-12-11.json` (42,5 kB) — bản trước khi sinh lại ngày 11/12; đề xuất xoá nếu không cần so lại. `vang/da/_cu_2026-12-10/` (3 file: `do_khuyu_dibo_f15.npz`, `do_khuyu_dibo_f31.npz`, `do_tong.json`) — thư mục "cũ" từ 10/12; chưa kiểm còn ai đọc, ghi để người dùng xét.

## C. Test hồ sơ MỘT LẦN của các hướng đã dừng — đề xuất DÈ DẶT

Đây là test `#[ignore]` chẩn đoán, số đo của chúng được các biên bản/báo cáo (`SO_SANH_PHU.md`, `SO_SANH_HINH_SUA.md`, `da_nguong_*.md`) dẫn để tái lập. Xoá thì mất cách tái lập số đo. Nếu xoá, nên xoá CẢ file lẫn thư mục cùng tên và đồng thời sửa dòng "Đo: cargo test ..." trong báo cáo.

| file | cỡ (file `.rs` chính) | hướng đã dừng | ai còn phụ thuộc |
|---|---|---|---|
| `crates/xuong-do-da/tests/ngoi_xom_cd.rs` + `ngoi_xom_cd/` (bien, soi) | 3,0 kB | bẹp đùi ngồi xổm (`DE_XUAT_20`, không đạt) | `ngoi_xom_cong.rs` còn `#[path]` vào thư mục này: xoá cùng hoặc giữ cả hai |
| `crates/xuong-do-da/tests/goc_ngon_cd.rs` + `goc_ngon_cd/` (bang, ts, uv) | 4,8 kB | gốc 4 ngón (`DE_XUAT_GOC`) | `goc_ngon_cong.rs` dùng chung |
| `crates/xuong-do-da/tests/co_ngua_cd.rs` + `co_ngua_cd/` (ca, phan_ra) | 4,2 kB | chẩn đoán cổ ngửa — LƯU Ý: `DE_XUAT_CO` là ứng viên ĐẠT, còn chờ bật; giữ để đo lại nền N | — |
| `crates/xuong-do-da/tests/ngon_cai_cd.rs` + `ngon_cai_cd/` | — | da ngón cái (`DE_XUAT_CAI`; ứng viên có dùng ở cấu hình C/F) | `ngon_cai_cong.rs` |
| `crates/xuong-do-da/tests/nam_tay_cd.rs` + `nam_tay_cd/` | — | chẩn đoán tư thế nắm tay | 16 `#[path]` — nhiều file dùng chung: KHÔNG xoá lẻ |
| `crates/xuong-do-da/tests/khuyu18_cd.rs` + `khuyu18_cd/` | — | chẩn đoán khuỷu #18 (đã chốt) | — |
| `crates/xuong-hinh-sua/tests/ke_cd.rs` | — | da kẽ cái–trỏ (DA-5.2, KHÔNG ĐẠT, cờ tắt) | mục 9 `SO_SANH_HINH_SUA.md` dẫn |
| `crates/xuong-do-da/tests/nguong_kha_thi.rs` + `nguong_kha_thi/` | 6,2 kB | khảo sát ngưỡng khả thi | chỉ chính nó |
| `crates/xuong-do-da/tests/moc_tham_chieu.rs` + `moc_tham_chieu/` (bang, gan_goc, nap) | 7,0 kB | đo mốc tham chiếu A14/AV1/B_*/A18 | **9 test khác `#[path]` vào `moc_tham_chieu/`** (`co_ngua_cd`, `goc_ngon_cd`, `goc_ngon_cong`, `kiem_nguong`, `kiem_nguong_loi`, `ngoi_xom_cd`, `nguong_de_xuat`, `nguong_loi`...). KHÔNG xoá nếu còn bất kỳ file nào trong số đó |
| `crates/xuong-do-da/tests/nguong_de_xuat.rs` + `nguong_de_xuat/`, `nguong_loi.rs` + `nguong_loi/`, `kiem_nguong.rs` + `kiem_nguong/`, `kiem_nguong_loi.rs` + `kiem_nguong_loi/` | 4,7 · 1,5 · 3,7 · 1,6 kB | test đề xuất/kiểm ngưỡng (`da_nguong_*.md`) | đều dùng `moc_tham_chieu/`; là hồ sơ của `da_nguong_de_xuat.md`, `da_nguong_kiem.md`, `da_nguong_loi_*.md` |

Gợi ý an toàn: nếu chỉ muốn dọn nhẹ, chỉ xoá `nguong_kha_thi*` và `khuyu18_cd*` (ít người phụ thuộc); các nhóm còn lại giữ làm hồ sơ.

## D. Test bị `#[ignore]` vì luật cũ

- `crates/xuong-do-da/tests/kiem_lat_mot_o.rs`: 2 test (`c_pha_thu_antonia`, `d_bao_toan_va_e_lot`, dòng ~92 và ~127) ghi "luật A đã thay bằng luật D, xem kiem_dem_mot_o". Đề xuất xoá HAI hàm test (không xoá cả file: phần `d2_tat_bang_duong_cu` còn dùng). Đây là sửa code, không phải xoá file; ghi ở đây để người dùng quyết. Bản trước dọn đã có ở mục A.

## E. Script `vang_py/_sinh_da*`

Đã grep: cả 21 script `_sinh_da_*.py` đều còn được script khác hoặc test tham chiếu (ví dụ `_sinh_da_nam_tay_moi.py` ← `nam_tay_cai_cong.rs`; `_sinh_da_vai_150_moi.py` ← `vai_150_cong.rs`; `_sinh_da_do_nen_v6.py` ← `nen_v6.rs`). KHÔNG đề xuất xoá script nào. (`vang_py/__pycache__/` là cache tự sinh, xoá được mà không mất gì — cũng không thuộc danh sách chính.)

## KHÔNG nên xoá (bản sao lưu DUY NHẤT của thứ đã bị ghi đè)

- `crates/xuong-do-da/src/nguong/bang_p_cu_2026-12-12.rs.txt` (3,2 kB), `nguong_cu_2026-12-12.rs.txt` (6,1 kB), `nen_o_cu_2026-12-12.rs.txt` (10,1 kB): bảng ngưỡng/nền CŨ, là chuẩn của `BangP::Cu` và của các test "cũ → mới" (`kiem_dot14`). Mất là không so lại được.
- `vang/da/nen_antonia_phu18_k6_v6e.npz` (+ `_rust.tsv`), `nen_tong_k6_v6e.json`, `nen_o_k6_v6e.rs.txt`: nền v6e = nền hiện tại từng byte; là nền chuẩn đã chốt sau khi rút gốc trỏ (người kiểm so bằng nó). Đừng xoá cho tới khi có nền kế tiếp.
- `ke_hoach/02_da.md.truoc_nguong_2026-12-12` (31,8 kB): bản `02_da.md` trước khi đổi bảng ngưỡng mức A; người kiểm dùng để diff 22 ô.
- `vang/da/do_da_goc_2026-12-11.json`, `do_soi_da_goc.json`: số đo gốc đang dùng.
- Mọi golden `*.npz` không nằm trong mục B (nhiều file là đáp án Python; không có công cụ sinh lại trên máy này).
- `kiem/bien_ban/DA-*.toml` (bản chính): hồ sơ nghiệm thu.

## Tổng kết

Mục đề xuất xoá (đếm từng file/cụm): A 11 · B 3 nhóm code sao lưu + 3 nhóm golden + 2 mục `.json`/`_cu` = 8 · C 10 (nhóm test hồ sơ, dè dặt) · D 1 (2 hàm test) · E 0. Cộng 30 mục, trong đó chắc chắn an toàn nhất là mục A (bản `.truoc_da19_*`) và mục B nhóm `v6a/v6d`.
