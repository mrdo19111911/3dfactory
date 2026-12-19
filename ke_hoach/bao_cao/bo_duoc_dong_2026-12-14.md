# Bộ được "bỏ được" miền DONG (2026-12-14). Chỉ là ứng viên, KHÔNG xoá gì; chờ người dùng duyệt.

Phạm vi: 6 crate `xuong-dong`, `-ik`, `-tac`, `-tron`, `-nhap`, `-do`. Tìm nơi gọi bằng chỉ mục tên trong toàn `crates/` (không chạy cargo). Đã có danh sách cũ `dong_de_xuat_xoa.md`; mục đã có ở đó chỉ dẫn chiếu.

## Số dòng `.rs` hiện tại (đếm bằng script, bỏ `*.truoc_*`)

| Crate | src | tests | examples |
|---|---|---|---|
| xuong-dong | 1752 | 3485 | 0 |
| xuong-dong-ik | 1294 | 2265 | 0 |
| xuong-dong-tac | 3556 | 4950 | 1777 |
| xuong-dong-tron | 1486 | 2573 | 0 |
| xuong-dong-nhap | 1212 | 2949 | 0 |
| xuong-dong-do | 1976 | 3328 | 25 |
| **Tổng** | **11276** | **19550** | **1802** |

Tổng cả 6 crate: 32628 dòng.

## 1. Hàm/struct/hằng `pub` hoặc riêng tư không có nơi gọi

**Không nơi gọi (chắc):**
- `xuong-dong/src/kieu.rs:57-63`, `pub fn lay_ten` (7 dòng). `grep lay_ten` chỉ ra đúng định nghĩa. Rủi ro thấp (API mới, không ai dùng).
- Ba hàm riêng tư `nhanh_trung_bit_cham` và `khung_that_trung_bit` (`xuong-dong-tac/src/di_bo/kiem_trung_bit.rs:87,98`) và `bao_tren_va_hai_dau` (`xuong-dong-tac/src/quay_nguoi/ha.rs:57`) đều là `#[test]` nằm trong `src`. Chúng vẫn chạy khi `cargo test`, nên KHÔNG phải code chết. Loại khỏi danh sách.

**Chỉ test gọi (ghi rõ, rủi ro vừa: bỏ là mất kiểm thử đi kèm):** 29 mục, đều `pub`. Ước lượng tổng ~200 dòng (chưa đo từng thân hàm).

| Vị trí | Mục | Ghi chú |
|---|---|---|
| xuong-dong-tron/src/gia.rs:18, :24 | `clip_con_lac_gia`, `dong_thoi_gian_gia` | |
| xuong-dong-tron/src/lop.rs:174, :196 | `mat_na_co_ban`, `lam_mem_bien` | |
| xuong-dong-tron/src/noi_suy.rs:61 | `slerp_ban_cau_f32` | |
| xuong-dong-tron/src/dong_thoi_gian/ray.rs:119, :129 | `dat_toc_do`, `dat_so_lap` | |
| xuong-dong-tac/src/gia.rs:23 | `khung_thieu_bat_buoc` | |
| xuong-dong-nhap/src/bvh_ghi.rs:83 | `ghi_bvh` | 14 chỗ test gọi |
| xuong-dong-nhap/src/bvh_sang_cd.rs:34 | `euler_sang_q` | |
| xuong-dong-nhap/src/gia.rs:187, :214 | `bvh_hop_le`, hằng `BVH_HONG_DS` | |
| xuong-dong-nhap/src/ten_xuong.rs:129, :158 | `chuan_hoa_ten`, `tra_ten` | |
| xuong-dong-ik/src/gia.rs:7, :12, :17, :31 | `ca_hai_doan_gia`, `ca_hai_doan_ngoai_tam`, `ca_hai_doan_sat_goc`, `dich_co_chan_truot` | |
| xuong-dong-ik/src/nhin.rs:64 | `gia_toc_goc` | |
| xuong-dong-do/src/ghe.rs:53 | `bo_qua_ghe` | src khác có `pub use` lại nó (`than_trong_tam.rs:181`); cần kiểm trước khi bỏ |
| xuong-dong-do/src/gia.rs:41, :86 | `ra_nghi_gia`, `ra_doi_xung_gia` | `ra_nghi_gia` có 16 chỗ re-export |
| xuong-dong-do/src/nguong.rs:40 | `nguong_nhap` | |
| xuong-dong-do/src/sai_so_ik.rs:8 | `sai_so_diem` | |
| xuong-dong-do/src/trong_tam.rs:172 | `trong_tam_nghi` | |
| xuong-dong/src/tay.rs:10 | hằng `GOC_NGOAI_MAC_DINH` | được 2 file test dùng, không bỏ |
| xuong-dong/src/xoay_tg.rs:78, :91 | `delta_thuan`, `tinh_tien_tg_thuan` | |

Lưu ý: tên chung như `so`, `u`, `dung`, `clip` dễ dương tính trong chỉ mục, nên các mục này chỉ là ứng viên; không mục nào trong nhóm này được xác nhận bằng compiler.

## 2. `#[allow(dead_code)]`

Có 6 chỗ, đều ở module helper dùng chung của test (`mod` được include ở nhiều file test):
- `xuong-dong/tests/chung_8_1/mod.rs:2`
- `xuong-dong-tac/tests/chung_tac/mod.rs:2`
- `xuong-dong-tac/tests/kiem_8_1_chung/mod.rs:3`
- `xuong-dong-tac/tests/kiem_8_1_v2_chung/mod.rs:4`
- `xuong-dong-tron/tests/chung_tron/mod.rs:3`
- `xuong-dong-tac/tests/kiem_8_1_v2b.rs:15` (một hàm)

Không che code chết trong `src`. Bỏ được: 0 dòng. Rủi ro: thấp (xoá allow sẽ chỉ sinh cảnh báo ở test nào không dùng hết helper). Không đề xuất bỏ.

## 3. File không được nối, bản sao lưu, example nháp

- **Không có file `src` nào mồ côi.** Năm file trông như "không khai báo" đều được nối bằng `#[path]`: `gia_dong.rs`, `gioi_han_ban_le.rs`, `gioi_han_kep.rs`, `bvh_doc_khop.rs`, `doi_xung_moi.rs`. Loại khỏi danh sách.
- **Bản sao lưu hôm nay** (`*.truoc_dong01_2026-12-14`), đều trong `xuong-dong-tac`:
  - `src/di_bo/tay.rs.truoc_dong01_2026-12-14`, 75 dòng
  - `tests/kiem_3_1.rs.truoc_dong01_2026-12-14`, 227 dòng
  - Tổng 302 dòng. Rủi ro vừa: đây là bản lưu có chủ đích cho việc đổi `dong01` hôm nay; nên giữ tới khi `dong01` được kiểm xong.
- **Example chẩn đoán `cd_*`** (`xuong-dong-tac/examples/`, 14 file, 1521 dòng): đã có trong `dong_de_xuat_xoa.md` §1, không cộng thêm. Ghi chú: `do_dong.rs`, `do_dong_that.rs`, `do_dong_mau.rs`, `do_xuong_ban_chan.rs` không nằm trong mục này.
- `xuong-dong-tron/tests/tam_c.rs`: 1 dòng (153 byte). Giữ theo lời người dùng.

## 4. Bản lặp (thân hàm giống nhau, đã so khi nêu)

Đối chiếu: hàm ≥4 dòng có thân chuẩn hoá giống hệt nhau. Con số "dòng" tính một bản trong mỗi cặp.

| Mục | Nơi | Dòng (một bản) | Rủi ro / ghi chú |
|---|---|---|---|
| `doi_xung` | xuong-dong-tac/tests/chay.rs:32 và di_bo.rs:96 | 16 | Đã diff: giống hệt. Thấp: gom về một helper chung. |
| `q_tu_mt` | xuong-dong-nhap/src/bvh_sang_cd.rs:173 và xuong-dong/src/xoay_tg.rs:46 | 4 | Giống hệt, nhưng nằm ở `src` của hai crate khác nhau. Vừa: gỡ cần đổi phụ thuộc. |
| `nap_di` và các hàm lặp | xuong-dong-nhap tests | ~27 | Chỉ GẦN giống (kiểu trả về khác nhau), không tính là bản lặp chắc. |
| `yaw` | xuong-dong-tac/tests/kiem_dau_dan.rs:8 và kiem_vong4.rs:13 | 12 | Giống hệt theo chuẩn hoá. Thấp. |
| `clips`, `chen` | xuong-dong-tac/tests/kiem_gai.rs và kiem_gai2.rs | 11 và 7 | Trùng với `kiem_gai2.rs` đã nằm ở mục §2 của danh sách cũ. |
| `ba_diem`, `goc_q`, `goc_thuc` | xuong-dong/tests/khop.rs và kiem_1_2.rs, kiem_1_4.rs | 7, 4, 4 | Giống hệt theo chuẩn hoá. |
| `khung_that` | xuong-dong-tac/examples/cd_that_chan.rs và cd_that_quay_nguoi_tam.rs | 6 | Trong các example `cd_*`, nên đi kèm mục §3. |
| `sang_tg` | xuong-dong-tac/examples/cd_that_khuyu.rs và khuyu2.rs | 4 | Như trên. |
| `dong_loi` | xuong-dong-nhap/tests/kiem_6_1.rs và kiem_6_1b.rs | 6 | Giống hệt. |
| `lech`, `ghep_het` | xuong-dong-tron/tests/kiem_5_5.rs và kiem_dtg_pha.rs | 6, 5 | Giống hệt. |
| `goc_goi` | xuong-dong-tac/tests/kiem_3_4.rs và kiem_4_1.rs | 6 | Giống hệt. |
| `so`, `fk`, `u`, `lech`, `dich_tu`, `tam_dau`, `goc_q` | nhiều file test | 4–6 mỗi cái | Trùng ở 2–3 file; danh sách đầy đủ trong `ket_qua.txt`. |

Tổng ước lượng bản lặp: ~140 dòng (một bản trong mỗi cặp), trong đó chắc là các mục giống hệt đã kiểm.

## 5. Test trùng nhau

Chưa có cặp test nào được chứng minh là trùng. Các cặp cùng tên sau thân khác nhau, KHÔNG kết luận trùng:
- `xuong-dong-nhap/tests/kiem_6_5.rs` và `sau_nhap.rs`: cùng `di_bo_phong_bvh_nhap_ve_khung_gia`, `clip_hong_khong_panic`. Đã diff: hai file khác nhau (106 và 104 dòng, khác phiên bản; kiem_6_5 ghi "vòng 2"). Không phải bản sao.
- `xuong-dong-ik`: `ca_xau_khong_panic`, `ca_xau`, `trong_gioi_han_lech_duoi_1_do`, `ngoai_tam_sai_bang_khoang_thieu` ở nhiều file. Chưa kiểm thân.
Nếu cần kết luận, phải so thân từng cặp.

## 6. Crate `xuong-dong-tron`

- Số dòng: src 1486, tests 2573, examples 0. Tổng 4059 dòng.
- Không crate nào khác phụ thuộc vào nó (chỉ `xuong-dong-tron/Cargo.toml` nhắc tên).

## Tổng dòng "bỏ được" theo nhóm

| Nhóm | Dòng | Ghi chú |
|---|---|---|
| 1. Không nơi gọi (chắc) | 7 | `lay_ten` |
| 1. Chỉ test gọi | ~200 (ước lượng) | 29 mục, rủi ro vừa |
| 2. allow | 0 | |
| 3. Bản sao lưu `truoc_dong01` | 302 | Giữ tới khi `dong01` kiểm xong |
| 3. Example `cd_*` | 1521 | Đã có trong `dong_de_xuat_xoa.md` §1 |
| 4. Bản lặp | ~140 | Chủ yếu test; `q_tu_mt` cần đổi phụ thuộc |
| 5. Test trùng | 0 | Chưa chắc cặp nào |

## 5 mục lớn nhất

1. `cd_*` examples, 1521 dòng (đã có trong danh sách cũ).
2. Test chỉ-test-gọi, ~200 dòng (ước lượng).
3. `kiem_3_1.rs.truoc_dong01_2026-12-14`, 227 dòng.
4. `tay.rs.truoc_dong01_2026-12-14`, 75 dòng.
5. Bản lặp `doi_xung` (16 dòng, chay.rs và di_bo.rs).

Giới hạn: quét theo tên và chỉ mục token, không qua compiler; hàm trùng so theo thân chuẩn hoá khoảng trắng. Cần `cargo build`/`test` để xác nhận trước khi xoá (không chạy theo yêu cầu).
