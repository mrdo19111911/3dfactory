# Đề xuất xoá — miền Xuất + Kiểm thử (2026-12-12)

CHƯA XOÁ GÌ. Đây chỉ là danh sách đề xuất; cần người dùng duyệt trực tiếp từng dòng.
Đường dẫn tương đối so với `D:\single-person-v4\xuong\` (viết tắt `X\`). "Miền này" = Xuất/Kiểm.

## A. Zip phát hành cũ trong `X\phat_hanh\` (sha256 đã tính thật)

| Đường dẫn | Loại | Dung lượng | sha256 | Lý do | Rủi ro / thay thế | Ai tạo |
|---|---|---|---|---|---|---|
| X\phat_hanh\xuong-0.1.1-win64.zip | tệp | 11.716.698 B | 6fb7f597f4229d4c345b8eca3563c7ac0bad41fb95f425db73452703fa51dcab | Bị 0.1.4 thay | Biên bản XUAT-7.2 vòng cũ trích sha này; thay bằng 0.1.4 | miền này |
| X\phat_hanh\xuong-0.1.2-win64.zip | tệp | 11.721.196 B | 94894aa8debdbbb15dfb00c76d5b01506d853bf7e313a91ebccfeda690b3575a | Bị 0.1.4 thay | như trên | miền này |
| X\phat_hanh\xuong-0.1.3-win64.zip | tệp | 11.751.922 B | 072d021d6d8e0f1bd7501fb4a481a17cb4cc45f9dafdc47e6d4fbff6da449130 | Bị 0.1.4 thay (sha khớp xuat_kiem.md dòng 158) | Biên bản 0.1.3 trích sha; mất bản để so ngược | miền này |
| X\phat_hanh\xuong-0.1.3-win64.zip.lan1_loi_home | tệp | 11.751.917 B | 763c427c6b456c1f02f9e95e165f3b408bb6ca0745851dbf3a00e5b1754a1e08 | Lần đóng 1 bị cổng chặn (GOI.json lộ `/home/`) | Không ai dùng; là bằng chứng lỗi đã sửa | miền này |

GIỮ: `xuong-0.1.4-win64.zip` 11.752.744 B, sha256 `ffb20c7f91893c8970a5850844163f962cc4c2e641d63042bd916a59caa6ca3c` (đã kiểm khớp đúng).
Cộng nhóm A: 46.941.733 B (~44,8 MiB).

## B. Thư mục `X\phat_hanh\ra\*` (13 thư mục; dung lượng đo thật)

| Đường dẫn | Loại | Dung lượng | Lý do | Rủi ro / thay thế | Ai tạo |
|---|---|---|---|---|---|
| ra\thu_kho_2026-12-12 | thư mục | 24.285.344 B | Gói chạy khô nháp | Không; gói thật đã ra | miền này |
| ra\sua_015549 | thư mục | 24.461.272 B | Gói thử khi sửa dong_goi | Không | miền này |
| ra\sua_015618 | thư mục | 24.461.224 B | như trên | Không | miền này |
| ra\gp_022858 | thư mục | 24.571.423 B | Chạy khô thử giấy phép | Không | miền này |
| ra\xuong-0.1.1-win64 | thư mục | 24.579.618 B | Gói khô 0.1.1, chưa ra zip | Không | miền này |
| ra\zip_082449 | thư mục | 28.091.864 B | Nguồn zip 0.1.1 (zip cũ đề xuất xoá ở A) | Chỉ xoá cùng A | miền này |
| ra\zip_104700 | thư mục | 28.102.281 B | Nguồn zip 0.1.2 | như trên | miền này |
| ra\zip_0.1.3_remap | thư mục | 28.150.135 B | Gói lần 1 0.1.3 (bị chặn) | Không | miền này |
| ra\zip_0.1.3_remap2 | thư mục | 28.150.230 B | Nguồn zip 0.1.3 | Chỉ xoá cùng A | miền này |
| ra\kiem_014358 | thư mục | 24.293.920 B | Gói người kiểm độc lập (XUAT-7.2) | Là BẰNG CHỨNG biên bản XUAT-7.2: xoá sau khi người dùng chốt, hoặc giữ | người kiểm (không rõ phiên) |
| ra\kiem2_015856 | thư mục | 24.461.249 B | Gói người kiểm vòng 2 | như trên; cần Grep biên bản trước khi xoá | người kiểm |
| ra\kiem3_023407 | thư mục | 24.572.129 B | Gói người kiểm vòng 3 (KHÔNG có trong tsv cũ) | như trên | người kiểm |

GIỮ: `ra\zip_0.1.4_113000` (28.152.728 B) = nguồn gói hiện hành.
Cộng nhóm B đề xuất: 308.180.689 B (~294 MiB), trong đó 3 thư mục người kiểm = 73.327.298 B (có điều kiện).

## C. `X\target-phat-hanh` (tổng 1.755.625.600 B, ~1,63 GiB)

Cấp 1: `release\`, `.rustc_info.json`, `CACHEDIR.TAG`. `release\` có `build\ examples\ incremental\`, 5 exe sạch (xuong 3.649.024; xuong-app 11.342.848; xuong-kiem 1.201.664; xuong-xem 9.541.120; kiem-vrm 338.944 B), `*.pdb`, `*.rlib`, `*.d`, `THONG_TIN_DUNG.json`.
- Mặc định GIỮ cả thư mục: exe trong `release\` là exe sạch (đã remap đường dẫn) của gói 0.1.4/0.1.3; dựng lại tốn thời gian.
- Phần dựng lại được (CHỈ nêu, KHÔNG đưa vào tổng): `build\`, `incremental\`, `examples\`, `*.pdb`, `*.rlib`, `*.d`. Xoá thì phải cargo lại mới đóng được gói mới.

| Đường dẫn | Loại | Dung lượng | Lý do | Rủi ro | Ai tạo |
|---|---|---|---|---|---|
| X\phat_hanh\exe_truoc_dung_lai_105427 | thư mục | 26.026.496 B (5 exe) | Sao lưu exe trước khi dựng lại có remap, để hoàn tác | Mất đường hoàn tác; exe hiện hành vẫn nằm ở target\release và target-phat-hanh\release | miền này |

## D. Ảnh ứng viên/nháp `X\kiem\anh_moi\` (tổng 543.667.505 B, ~518 MiB)

Bộ chuẩn `anh_chuan\kiem` có nguồn BMP ghi ở `DUYET.toml` = `cho_duyet_062152`. `anh_chuan\xem` (BMP + PNG) và `anh_chuan\gd` là bộ chuẩn khác.

D1. Đề xuất xoá:
| Đường dẫn | Loại | Dung lượng | Lý do | Rủi ro | Ai |
|---|---|---|---|---|---|
| X\kiem\anh_moi\chup_lai_duyet_9_debug | thư mục | 7.078.374 B | Chụp lại 9 ảnh, trùng từng byte | Không | miền này |
| X\kiem\anh_moi\chup_lai_duyet_9_phathanh | thư mục | 7.078.374 B | như trên | Không | miền này |
| X\kiem\anh_moi\cho_duyet_mat_cuoi_134933 | thư mục | 6.050.846 B | Phương án A mắt cuối (không chọn) | Biên bản có thể trích; Grep trước khi xoá | miền này |
| X\kiem\anh_moi\tam | thư mục | 580.012 B | Nháp | Chưa xem nội dung | không rõ |

D2. Tuỳ chọn, KHÔNG tính vào tổng (test/script ghi lại vào đây mỗi lần chạy; xoá rồi chạy test thì sinh lại, một số test đọc ảnh cũ): kiem_dot4 154.570.458; kiem_xem_1_4 155.406.584; kiem_dot3 41.091.471; xem_7_1 30.281.891; kiem_dot2 28.085.492; gd_8_1 23.041.620; app_gia 16.897.188; kiem_xem_1_1 8.761.028; cho_duyet 6.767.708 (có tham chiếu "CHƯA có ảnh chuẩn", chờ duyệt) ... Cần từng miền xác nhận. Các tệp rời ở gốc anh_moi (xem_gia/nguoi_truoc/ben.bmp 4×4,6 MB, luoi_4_anh.png...) nghi trùng `anh_chuan\xem`, chưa so sha.

GIỮ: `cho_duyet_062152` (7.082.750 B), `cho_duyet_dung_nghi_121103` (5.566.225 B), `cho_duyet_mat_cuoi_dung_nghi_135122` (9.253.969 B): BMP NGUỒN của ảnh chuẩn / bằng chứng duyệt; `lan0` và `xem_kieu` (cùng 3.072.216 B, có thể trùng nhau, chưa so).
Cộng D1: 20.787.606 B.

## E. Kết quả chạy cũ trong `X\kiem\`

| Đường dẫn | Loại | Dung lượng | Lý do | Rủi ro | Ai |
|---|---|---|---|---|---|
| X\kiem\ra_tong\20261212_112152 | thư mục | 69.612 B (cả ra_tong) | Kết quả cong_tong.py một lần chạy | Nhỏ; báo cáo đã gộp kết quả | miền này |
| X\kiem\so_do_tang\* (11 JSON) | thư mục | 62.363 B | Sơ đồ tầng đã sinh | `do_lai_2026-12-12b.json` có thể là bằng chứng; hỏi miền trước | miền này |
| X\kiem\__pycache__ | thư mục | 173.845 B | Bytecode, tự sinh lại | Không | tự sinh |
| X\kiem\thu_gltf\__pycache__ | thư mục | không đo | như trên | Không | tự sinh |

Không có tệp `.truoc_*`/sao lưu nào ở gốc `kiem\` ngoài những tệp dưới đây.
GIỮ (KHÔNG đề xuất xoá): `kiem\anh_chuan\kiem\DUYET.toml.truoc_20261212_135559`, `_135605`, `_141404` và `kiem\anh_chuan\kiem\_thay_the\` (bằng chứng duyệt); các tệp `*_truoc.png/bmp` là TÊN ẢNH (mặt trước), không phải sao lưu; `kiem\thu_vrm`, `kiem\thu_gltf` là công cụ/thử còn dùng (thu_vrm có `ra\` 4,6 MB, giữ).
Cộng E: 305.820 B.

## F. Scratchpad phiên `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad` (tổng 9.036.127.091 B, ~8,4 GiB)

Lưu ý: scratchpad có thể tự mất khi khởi động lại; nằm ngoài dự án. Phần lớn là ~75 thư mục nháp. Lớn nhất: kiem_dot 3.442.990.740; kiem_dot2 2.773.009.239; kiem_thua 418.917.346; kiem_dot3 315.041.075; kiem_v24 150.351.409; sua_v6 145.390.449; kiem_v13 146.330.480; kiem_v19 135.759.262; kiem_v8 134.958.700; kiem_v14 125.952.648; kiem_v12 93.735.233; tg_DA03 113.918.704; kiem_v22 76.391.061; kiem_v16 74.552.244; sinh_lai_22 65.856.563; kiem_v23 60.560.842; kiem_v9 52.478.583; goi013_sach/2/3, hd_goi2/3, zip_thu (~28–29 MB mỗi cái, gói thử). Đề xuất xoá cả thư mục sau khi đóng miền.
GIỮ tới khi đóng miền (bản sao lưu "trước khi sửa" còn giá trị): `Cargo.lock.truoc` (96.388), `handoff.truoc`, `KIEM-3.1.toml.truoc`, `KIEM-3.1.toml.truoc_duong_duyet_them`, `kiem.toml.truoc`, `XUAT-7.2.truoc_sua_gd81.toml` (62.219), `xuat_kiem.md.truoc` (49.118), `DUYET_truoc_xacnhan.toml`, `DUYET_that_truoc_xacnhan.toml`, `sha_truoc.txt`, `LUAT_MOI.md`, `LUAT_TAC_GIA.md`, thư mục `bo_theo_loi` (nháp ghi lại), `duyet_them`, `giay_to`. Hai thư mục `dung_nghi_lan2_121103`, `mat_cuoi_*`, `lan2_062152` (2,3–7 MB, ảnh ứng viên cũ) cũng nên giữ tới khi đóng.
Cộng F: ~9,04 GB (tính cả phần GIỮ, phần GIỮ chỉ ~0,3 MB tệp rời + vài thư mục nhỏ).

## G. Mục còn tồn tại từ `X\kiem\de_xuat_xoa.tsv` cũ (nguồn: tsv cũ; đã Test-Path)

| Đường dẫn | Loại | Dung lượng | Ghi chú từ tsv cũ | Ai |
|---|---|---|---|---|
| X\plugins\khung\chay.py | tệp | 2 KB | Đáp án đối chiếu cho khung_rs; chỉ xoá sau GD-9.2. KHÔNG thuộc miền này, nên GIỮ | miền khung |
| X\crates\xuong-xem\src\main.rs.cho | tệp | 804 B | lib.rs:9 ghi "giữ theo quyết định của người dùng" → GIỮ | miền xem |
| X\vang\xuat\_cu_2026-12-10 | thư mục | ~32 MB | RỦI RO CAO: KIEM-2.2, XUAT-2.10, XUAT-2.11 trích làm bằng chứng → GIỮ tới khi chốt | miền Xuất |
| X\vang\da\do_soi_da_goc_cu_2026-12-11.json | tệp | 42 KB | Bằng chứng DA-0.3b, kiem\cong\da.toml:17 trích → GIỮ | miền Da |
| X\_thu | thư mục | 112.558.358 B | Test xuong-vai/xuong-toc ghi lại mỗi lần chạy → xoá xong sinh lại; người dùng xem nội dung trước | nhiều miền |
| X\vang_py\__pycache__ | thư mục | không đo | Bytecode tự sinh | tự sinh |
| X\target\release\ (~55 exe thử) | thư mục | chưa đo (không quét) | Không đụng xuong-xem/xuong/xuong-kiem/xuong-app/kiem-vrm.exe; từng miền xác nhận | nhiều miền |
Đã gộp vào nhóm A/B/C/D/E/F: mọi mục ra\*, zip, exe_truoc_dung_lai_105427, target-phat-hanh, chup_lai_*, cho_duyet_*, ra_tong, scratchpad/hd_thu (hd_thu hiện 544.640 B).
Cộng G đề xuất (chỉ `_thu` + pycache nhỏ): ~112,6 MB; `vang\xuat\_cu` (~32 MB) không đưa vào vì GIỮ.

## Tổng dung lượng thu hồi nếu xoá hết nhóm đề xuất (không tính F, C-trừ exe_truoc, D2)

A 46.941.733 + B 308.180.689 + C(exe_truoc) 26.026.496 + D1 20.787.606 + E 305.820 + G(_thu) 112.558.358 = **514.800.702 B (~491 MiB)**.
Cộng thêm F (scratchpad): ~9.036.127.091 B (~8,4 GiB) ⇒ tổng ~9,55 GB.
Phần dựng lại được của target-phat-hanh (tuỳ chọn): ~1,7 GB tối đa (trừ ~26 MB exe), không khuyến nghị.

## Danh sách GIỮ (tóm tắt)
- `phat_hanh\xuong-0.1.4-win64.zip` (sha ffb20c7f…a3c) và `phat_hanh\ra\zip_0.1.4_113000`: gói hiện hành + nguồn.
- `target-phat-hanh\release\*.exe` (5 exe sạch) + `THONG_TIN_DUNG.json`: nguồn exe của gói.
- `kiem\anh_chuan\` (kể cả `DUYET.toml.truoc_*`, `_thay_the\`): bằng chứng duyệt.
- `anh_moi\cho_duyet_062152`, `cho_duyet_dung_nghi_121103`, `cho_duyet_mat_cuoi_dung_nghi_135122`: BMP nguồn ảnh chuẩn.
- `vang\xuat\_cu_2026-12-10`, `vang\da\do_soi_da_goc_cu_2026-12-11.json`, `plugins\khung\chay.py`, `main.rs.cho`: bằng chứng / quyết định người dùng.
- Scratchpad: các tệp `.truoc*` và thư mục liệt kê ở F, tới khi đóng miền.

## Điều bất thường
- Mọi 6 mục tsv cũ kiểm được đều còn trên đĩa; `kiem3_023407` (24,6 MB) có trong `ra\` nhưng KHÔNG có trong tsv cũ.
- `xuong-0.1.3-win64.zip.lan1_loi_home` bị Get-FileHash liệt kê hai lần do glob chồng (cùng sha), không phải hai tệp.
- Tệp tsv cũ bị hiển thị lỗi mã hoá trong PowerShell (UTF-8 không BOM); nội dung vẫn đọc được.

**Chưa xoá gì; cần người dùng duyệt trực tiếp.**

## Bổ sung 2026-12-14 (chỉ lập danh sách, CHƯA xoá gì)
Thư mục nháp mới trong scratchpad (`C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`), dung lượng đo bằng `du -sh`:

| Thư mục | Dung lượng | Lý do |
|---|---|---|
| `kiem_vrm_1213\` | 5,1 GB, trong đó `target_nhap\` 4,4 GB | Thư mục dựng cargo nháp để đo VRM; xoá được khi đóng miền (dựng lại được) |
| `kiem_cong_1213\` | 57 MB | Nháp kiểm cổng tổng 12-13 |
| `kiem_cong_1214\` | 42 MB | Nháp kiểm cổng tổng 12-14 |
| `cong_tong_sua_1213\` | 48 KB | Bản sửa/bản cũ mã cổng tổng 12-13 |
| `cong_tong_sua_1214\` | 156 KB | Bản sửa/bản cũ mã cổng tổng 12-14 |
| `giay_to_1213\` | 88 KB | Bản cũ giấy tờ ngày 13 (`truoc\`) |
| `may_ranh_1214\` | 291 KB | Script/số đo đêm máy rảnh (gen_md3, do_tung_cong2, kết quả đo 50 cổng) |
| `cuoi_1214\` | 312 KB | Bản cũ mọi tệp sửa ở PHẦN 1 cuối đợt (`truoc\`) và gen_md3.py mới |

Tổng ≈ 5,3 GB (chủ yếu `kiem_vrm_1213\target_nhap`). Đề xuất: xoá cả 8 khi người dùng duyệt và miền đóng; các thư mục nhỏ nên giữ tới khi kiểm độc lập lại PHẦN 1 xong.

Trong `kiem\ra_tong\` (đề xuất GIỮ, là bằng chứng):
- `20261213_221444` (57 KB): lượt tầng nhanh lúc máy bận, trượt trần 900 s; bằng chứng.
- `20261214_005307` (69 KB, tác giả, 351 s) và `20261214_010928` (69 KB, người kiểm, 301 s): bằng chứng KIEM-4.2.

## Bổ sung 2026-12-14 (máy rảnh 2) — chỉ lập danh sách, CHƯA xoá gì
Thư mục nháp mới trong scratchpad (`C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`), đo bằng `du -sh`:

| Thư mục | Dung lượng | Lý do |
|---|---|---|
| `may_ranh2_1214\` | 403 KB | Số đo thô của tác giả (do_v1..v4), do3.py, gop5.py, gen_md4.py, bản `truoc\`; bằng chứng của `do_lai_2026-12-14b.json` |
| `kiem_mr2_1214\` | 163 MB, trong đó `ca_pha_tmp\` 104 MB, `dot_bien\` 52 MB, `cay\` 6,6 MB | Nháp người kiểm vòng 6: bản sao cây kiem cho ca phá và đột biến (dựng lại được), do4.py, số đo mẫu + đầu ra lần trượt (`do_mau_dau_ra\`), số đo MAT-6.3/DA-0.2, bản `truoc\` |

Đề xuất: `ca_pha_tmp\` và `dot_bien\` xoá được ngay khi người dùng duyệt (dựng lại bằng `ca_pha.py`, `dot_bien.py`); phần còn lại giữ tới khi KIEM-4.2 đóng.

Trong `kiem\ra_tong\` (đề xuất GIỮ, là bằng chứng KIEM-4.2 vòng 6):
- `20261214_044613` (73 KB): lượt tầng nhanh của tác giả, 415,95 s, mã 1.
- `20261214_062944` (73 KB): lượt tầng nhanh của người kiểm, 637,8 s, mã 1, 9 LỖI TẦNG.

**Chưa xoá gì; cần người dùng duyệt trực tiếp.**

## Bổ sung 2026-12-14 sáng (dựng sẵn + 5 đường lọt) — chỉ lập danh sách, CHƯA xoá gì
Thư mục nháp mới trong scratchpad (`C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`), đo bằng `du -sh`:

| Thư mục | Dung lượng | Lý do |
|---|---|---|
| `dung_san_1214\` | 5,2 MB | Nháp tác giả: `truoc\` (bản trước khi sửa), `cu\` (mã cũ dựng lại để chạy test mới), gen_md5.py |
| `kiem_dung_san_1214\` | 5,1 GB, trong đó `ban\xuong\crates\` 4,7 GB (người kiểm chép nhầm cả `crates\`, không cần) | Nháp người kiểm: `ban\` (bản sao cho đột biến), `ca_moi\`, `ca_cu\` (cây ca phá), ca_pha.py, dot_bien.py, kết quả, `truoc\` (bản trước các tệp người kiểm sửa) |

Đề xuất: `kiem_dung_san_1214\ban\` (đặc biệt `ban\xuong\crates\`), `ca_moi\`, `ca_cu\` xoá được ngay khi người dùng duyệt (dựng lại được); `truoc\` và hai nháp giữ tới khi KIEM-4.2 đóng.

Thư mục tạm của XEM-7.3 trong `%TEMP%` (`C:\Users\Ryzen\AppData\Local\Temp\`), mỗi cái ~1,5 MB, tổng ~22 MB; nghi gây XEM-7.3 thất thường khi PID trùng (miền Xem xử lý):

| Thư mục | Ngày sửa |
|---|---|
| `xuong_ve_quay_449112_du` | 2026-12-11 17:58 |
| `xuong_ve_quay_607452_du` | 2026-12-11 18:48 |
| `xuong_ve_quay_529136_du` | 2026-12-11 19:27 |
| `xuong_ve_quay_725620_du` | 2026-12-11 22:46 |
| `xuong_ve_quay_566284_du` | 2026-12-11 23:12 |
| `xuong_ve_quay_31960_du` | 2026-12-12 00:16 |
| `xuong_ve_quay_35936_du` | 2026-12-12 00:30 |
| `xuong_ve_quay_37076_du` | 2026-12-12 00:31 |
| `xuong_ve_quay_36340_du` | 2026-12-12 00:34 |
| `xuong_ve_quay_37680_du` | 2026-12-12 00:51 |
| `xuong_ve_quay_32420_du` | 2026-12-12 04:43 |
| `xuong_ve_quay_26288_du` | 2026-12-12 06:32 |
| `xuong_ve_quay_32180_du` | 2026-12-12 06:36 |
| `xuong_ve_quay_5044_du` | 2026-12-12 06:38 |

**Chưa xoá gì; cần người dùng duyệt trực tiếp.**

### Nối 2026-12-14 trưa: nháp lượt "sửa gom" + kiểm lại (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `sua_gom_1214b\` | 27 MB | Nháp tác giả: `truoc\` (116 KB, bản trước khi sửa), `cay_truoc\`, `mut1\`, `mut2\`, `mut3\` (mỗi cái 6,7 MB, bản sao `kiem\` + `ke_hoach\` để thử đột biến), ke_hoach_nhanh.txt |
| `kiem_sua_gom_1214b\` | 229 MB | Nháp người kiểm: `mut\` (95 MB, 14 bản sao cho đột biến), `pha\` (134 MB, 21 cây ca phá), `truoc\` (64 KB, bản trước các tệp người kiểm sửa), vong_vrm.py, dot_bien.py, pha.py, các tệp kết quả .txt/.json |

Không có thư mục nào chép `crates\` hay `target\`. Đề xuất: `mut*\`, `pha\`, `cay_truoc\` xoá được ngay khi người dùng duyệt (dựng lại được); hai thư mục `truoc\` giữ tới khi KIEM-4.2 đóng. **Chưa xoá gì.**

### Nối 2026-12-14 08:5x: nháp đợt "máy rảnh 3" + người kiểm vòng 7 (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `may_ranh3_1214\` | ~111 KB | Nháp tác giả: do1.txt, do2.txt, nhanh_out.txt, khung.txt, gio_nhanh.txt, gen_d.py, gop_d.py, `truoc\` (da/vai/mat.toml + TANG_CONG.md trước khi sửa) |
| `kiem_mr3_1214\` | ~240 KB | Nháp người kiểm: `truoc\` (bản trước khi sửa: TANG_CONG.md, KIEM-4.2.toml, KIEM-1.8.toml, xuat_kiem.md, tệp đề xuất này, handoff miền), khung.txt, ke_hoach_dung.txt, v7.toml |

Đề xuất GIỮ `xuong\kiem\ra_tong\20261214_084122\` (~80 KB): bằng chứng lượt tầng nhanh đầu tiên có dựng sẵn (biên bản KIEM-4.2 vòng 7 trỏ tới). Hai nháp trên giữ tới khi KIEM-4.2 đóng. Không có thư mục nào chép `crates\` hay `target\`. **Chưa xoá gì.**

### Nối 2026-12-14 ~09:35: nháp đợt sinh lại đáp án nguoi_k8/nguoi_phu (TAY_NGOAI 9°) (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `sinh_lai_k8_1214\` | ~6 KB | Nháp tác giả: sha_cu.txt, sha_moi.txt, sinh.log |
| `kiem_sinh_lai_1214\` | ~47 MB | Nháp người kiểm: `vang\xuat\` (~32 MB, bản sinh độc lập nguoi_k8/nguoi_phu), `anh\` (~15 MB, 12 BMP chụp thử + 2 GLB bỏ hoạt ảnh), `truoc\` (bản trước khi sửa: xuat_kiem.md, KIEM-2.2.toml, tệp đề xuất này, handoff miền), các script so (.py) và đầu ra cổng (.json/.txt) |
| `kiem18_1214\` | ~16 KB | Nháp đợt đo lại KIEM-1.8 |

Đề xuất: `kiem_sinh_lai_1214\vang\` và `kiem_sinh_lai_1214\anh\` xoá được ngay khi người dùng duyệt (dựng lại được); `truoc\` và các tệp nhỏ giữ tới khi KIEM-4.2 đóng.

Đề xuất **GIỮ** `xuong\vang\xuat\_truoc_tay9_2026-12-14\` (~32 MB: nguoi_k8/nguoi_phu .glb/.npz + KHOA.md bản 8°): bằng chứng/đường lùi của lần sinh lại, biên bản KIEM-2.2 trỏ tới. **Chưa xoá gì.**

| `tang_nhanh_1214e\` | nhỏ (~vài trăm KB) | Nháp lượt tầng nhanh 2026-12-14 sau góc tay 9°: đầu ra lượt, đo KIEM-3.2, bản trước (`truoc\`). Giữ tới khi KIEM-4.2 đóng. **Chưa xoá gì.** |

### Nối 2026-12-14 ~10:35: nháp người kiểm độc lập lượt tầng nhanh 09:56 (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `kiem_tang_nhanh_1214e\` | ~250 KB | Nháp người kiểm: `truoc\` (bản trước khi sửa: KIEM-4.2/1.8/3.2.toml, xuat_kiem.md, tệp đề xuất này, handoff miền), soat.py + soat_ra.txt, thu.py + thu_ra.txt (thí nghiệm KIEM-1.8 E1–E4), khung.txt, pytest.txt, bien_ban_*.txt, các khối nháp .toml/.md |

Đề xuất GIỮ `xuong\kiem\ra_tong\20261214_095615\` (bằng chứng KIEM-4.2 vòng 8 và KIEM-1.8 vòng 2). Nháp trên giữ tới khi KIEM-4.2 và KIEM-1.8 đóng. Không chép `crates\` hay `target\`. **Chưa xoá gì.**

| `scratchpad\sua_kiem18_1214\` | nhỏ | Nháp sửa KIEM-1.8 (2026-12-14): `truoc\co_file.rs`, a1–a3.json, c.out (đầu ra tầng nhanh), c_gio.txt. Đề xuất GIỮ tới khi người kiểm đóng. |
| `xuong\kiem\_truoc_sua\co_file.rs.truoc_2026-12-14` | ~6 KB | Bản test trước khi sửa. Đề xuất GIỮ (để hoàn tác/đối chiếu). |
| `xuong\kiem\ra_tong\20261214_103344\` | nhỏ | Lượt tầng nhanh sau sửa test. Đề xuất GIỮ. |

### Nối 2026-12-14 ~10:50: nháp người kiểm độc lập sửa test KIEM-1.8 + lượt 10:33 (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `kiem_sua_kiem18_1214\` | ~60 KB | Nháp người kiểm: `truoc\` (bản trước khi sửa: KIEM-1.8.toml, KIEM-4.2.toml, xuat_kiem.md, tệp đề xuất này, handoff miền), phan_tich.py, v3_k18.toml, v9_k42.toml, vai1–3.json + vai_exe1–3.txt (VAI-2.7 chạy lại), k18_1–3.json + cofile_exe1–3.txt (KIEM-1.8 đo ấm), khung.txt, bienban_*.txt |

Đề xuất GIỮ `xuong\kiem\ra_tong\20261214_103344\` (bằng chứng KIEM-1.8 vòng 3 và KIEM-4.2 vòng 9). Nháp trên giữ tới khi KIEM-4.2 đóng. Không chép `crates\` hay `target\`. **Chưa xoá gì.**

### Nối 2026-12-14 ~13:15: lượt --tang day-du đầu tiên

| Đường dẫn | Cỡ | Nội dung / đề xuất |
|---|---|---|
| `xuong\kiem\ra_tong\20261214_110520\` | vừa | Lượt day-du đầy đủ (tong.json + mien_*.json). Đề xuất GIỮ. |
| `scratchpad\day_du_1214\` | nhỏ | day_du.out, chay_lai.txt, o.json, e.txt (nháp). Đề xuất GIỮ tới khi người kiểm xong, sau đó có thể xoá. |


### Nối 2026-12-14 ~13:30: nháp người kiểm độc lập lượt day-du (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Cỡ | Nội dung |
|---|---|---|
| `kiem_day_du_1214\` | ~340 KB | Nháp người kiểm: `truoc\` (bản trước khi sửa: KIEM-4.2.toml, KIEM-1.8.toml, xuat_kiem.md, tệp đề xuất này, handoff miền), dem.py + dem.out (đếm lượt), v10_k42.toml, kiem_doc_lap.md, bienban.txt |

Đề xuất GIỮ `xuong\kiem\ra_tong\20261214_110520\` (bằng chứng KIEM-4.2 vòng 10). Nháp trên giữ tới khi KIEM-4.2 đóng. **Chưa xoá gì.**


### Nối 2026-12-14 ~15:00: đổi opt-level s → 3 (trong `xuong\` và `...\scratchpad\`)

| Đường | Nội dung |
|---|---|
| `xuong\Cargo.toml.truoc_opt3_2026-12-14.bak` | Bản sao lưu Cargo.toml trước khi đổi opt-level. Đề xuất GIỮ (để đối chiếu/khôi phục) |
| `...\scratchpad\opt3_1214\` | Nháp: dung.py/out, *.json từng cổng, so.py, chay_*.sh, log. Có thể xoá sau khi người kiểm xong |

**Chưa xoá gì.**


### Nối 2026-12-14 ~16:45: xếp lại tầng theo cách A sau opt-level 3 (trong `xuong\` và `...\scratchpad\`)

| Đường | Nội dung |
|---|---|
| `xuong\kiem\so_do_tang\do_lai_2026-12-14f.json` (+ `tong_hop_2026-12-14f.json`) | Bản ghi đo gốc 201 lệnh + tổng hợp. Đề xuất GIỮ (cổng tổng đối chiếu; tệp khoá lịch sử) |
| `xuong\kiem\_truoc_sua\{da,dong,gd,kiem,mat,toc,vai,xem,xuat}.toml.truoc_xep_tang_2026-12-14` | Bản sao toml trước khi sửa dòng `tang`. Đề xuất GIỮ tới khi người kiểm xong |
| `xuong\kiem\ra_tong\20261214_163217\` | Lượt tầng nhanh xác nhận sau xếp lại (329 cổng, 2 lỗi tầng KIEM-1.8/KIEM-2.2). Đề xuất GIỮ (bằng chứng) |
| `...\scratchpad\xep_tang_1214\v2\` | Nháp: chon.py/json, do_vong.py + log, xep.py, gen_md.py, bang.py, vai5/ (đầu ra 10 lần VAI), nhanh.out, truoc/ (bản sao trước). Có thể xoá sau khi người kiểm xong |
| `...\scratchpad\xep_tang_1214\` (không có v2) | Nháp của agent bị ngắt (do_vong.py, sach.py, t.ps1...). Có thể xoá |

**Chưa xoá gì.**


### Nối 2026-12-14 ~17:05: nháp người kiểm độc lập xếp lại tầng (trong `C:\Users\Ryzen\AppData\Local\Temp\claude\s\607002077361\scratchpad\`)

| Thư mục | Nội dung |
|---|---|
| `kiem_xep_tang_1214\` | Nháp người kiểm vòng 11: `truoc\` (bản trước khi sửa: KIEM-4.2.toml, KIEM-1.8.toml, xuat_kiem.md, tệp đề xuất này, handoff miền), soat.py/.out, diff_toml.py/.out, luot.py/.out, thu5.py/.out + `thu5\` (đầu ra 5+5 lần KIEM-1.8/KIEM-2.2), test_thang.out, khung.out, pytest.out, target_moi.txt, v11_dau.toml. Giữ tới khi KIEM-4.2 đóng |

Đề xuất GIỮ `xuong\kiem\ra_tong\20261214_163217\` (bằng chứng KIEM-4.2 vòng 11). **Chưa xoá gì.**

### Nối 2026-12-14 ~18:15: lượt day-du 17:03 + chạy lại xem/xuat + đo g (tác giả day_du2)

| Đường dẫn | Nội dung | Đề xuất |
|---|---|---|
| `scratchpad\day_du2_1214\` (và `v2\`: xem.out, xuat.out, tong_ket.py/.out, do.out, xep_g.py, gen_md_g.py, pytest.out, khung.out, `truoc\`) | Nháp tác giả: đầu ra lượt, tổng kết 3 nguồn, bản trước các tệp sửa | xoá được sau khi người dùng đồng ý |
| `kiem\ra_tong\20261214_170339\` | Lượt day-du 17:03 (xem/xuat là tệp rỗng do 0xC0000142) | GIỮ (bằng chứng) |
| `kiem\ra_tong\20261214_1800_xem\`, `20261214_1804_xuat\` | Chạy lại xem/xuat, 32/32 và 81/81 đạt | GIỮ |
| `kiem\so_do_tang\do_lai_2026-12-14g.json`, `tong_hop_2026-12-14g.json` | Số đo mới (lịch sử, khoá sha256) | GIỮ |
| `kiem\_truoc_sua\{kiem,xem}.toml.truoc_day_du2_2026-12-14` | Bản toml trước khi đổi tầng | GIỮ |
| Nháp `…\scratchpad\sua_quet_1214\` (script ds.py, truoc_ds.txt, sau_ds.txt, diff, đầu ra lượt) | Thu hẹp phép duyệt test KIEM-1.8 | GIỮ |
| `kiem\_truoc_sua\co_file.rs.truoc_thu_hep_quet_2026-12-14` | Bản test trước thu hẹp | GIỮ |
| `kiem\ra_tong\20261214_181810` | Lượt nhanh 18:18 (trượt trần 900 s, miền xuat quá giờ) | GIỮ |
| `kiem\so_do_tang\do_lai_2026-12-14h.json` | Đo sạch KIEM-1.8 sau thu hẹp (lịch sử, khoá sha256) | GIỮ |

**Chưa xoá gì.**

### Bổ sung 2026-12-14 ~19:00 (người kiểm độc lập thu hẹp KIEM-1.8 + lượt 18:18)
| Đường dẫn | Là gì | Đề xuất |
|---|---|---|
| `…\scratchpad\kiem_thu_hep_1214\` (so_tap_rs.py/.out, so_luot.py/.out, th_g.txt, khung.out, pytest.out, `truoc\` = bản trước KIEM-1.8.toml, KIEM-4.2.toml, xuat_kiem.md, đề xuất xoá, handoff) | Nháp người kiểm | xoá được sau khi người dùng đồng ý (giữ tới khi KIEM-4.2 vòng 13 xong) |
| Thư mục tạm cổng để lại trong `%TEMP%` (`kiem9_cli_*`, `kiem9_luong_*`, `kiem_gd_8_1 *`, `xuong_kiem_*`, `xuong_gd_8_1_*`, 18:22–18:23) | Do cổng gd/kiem trong lượt, không thuộc dự án | hỏi người dùng; không tự xoá |

**Chưa xoá gì.**

### Bổ sung 2026-12-14 ~23:50 (người kiểm độc lập lượt day-du sau refactor, KIEM-4.2 vòng 13)
| Đường dẫn | Là gì | Đề xuất |
|---|---|---|
| `kiem\ra_tong\20261214_day_du_sau_refactor_xuat`, `_vai`, `_toc`, `_xem` | Nửa 2 lượt --tang day-du sau refactor (cùng `kiem\ra_tong\20261214_day_du_sau_refactor` = một lượt ghép 5 thư mục; bằng chứng KIEM-4.2 vòng 13) | GIỮ |
| `…\scratchpad\refactor_xk_1214\kiem_toan_du_an\` (gop_doc_lap.py, phu_doc_lap.py, quet_rs.py, ghi_k42.py, *.out, khung.out, pytest.out, khoi_xuat_kiem.md, `truoc\` = bản trước KIEM-4.2.toml, KIEM-1.8.toml, xuat_kiem.md, đề xuất xoá, handoff) | Nháp người kiểm | GIỮ (xoá được sau khi người dùng đồng ý, không trước khi KIEM-4.2 đóng) |

**Chưa xoá gì.**
