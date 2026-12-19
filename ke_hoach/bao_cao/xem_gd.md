# Báo cáo miền XEM + GIAO DIỆN (XEM, GD)

Cập nhật 2026-12-11 tối (sau LƯỢT SỬA GOM + lượt test 2 + kiểm độc lập đợt 6). **MIỀN TẠM DỪNG SẠCH**, chờ điều phối gọi lại. Không agent nào đang chạy. Không mở mục mới (XEM-5.1, 8.3, GD-7.x) trong lượt này.

Luật đang hiệu lực: không xoá file nào; `target/release/xuong-xem.exe` của người dùng không tắt, không ghi đè; tối đa 2 agent cùng lúc ("làm từ từ", "làm tới đâu gọn tới đấy"); sonnet mặc định, opus chỉ việc khó; nhịp code một lượt → test một lượt → kiểm một lượt → sửa gom. Lượt không có gì mới chỉ kết bằng ".".

## EXE GD BẢN CUỐI (2026-12-12 07:38) — đọc đầu tiên

**exe GD bản cuối:** dựng bằng `cargo build --release -p xuong-cli --offline` rồi `-p xuong-app --offline` (đúng 2 crate, tuần tự).

| Tệp | Giờ dựng | Kích thước | sha256 |
|---|---|---|---|
| `target\release\xuong.exe` | 2026-12-12 07:35:56 | 3.650.048 byte | `1e9e481a08dc20dfb8ee9201cc180ce8f3663e8c8897c933ee9c445ae724ec41` |
| `target\release\xuong-app.exe` | 2026-12-12 07:37:59 | 11.350.016 byte | `c8ab76ad78d31e3ebd025f05e6273738410e2ccd8f55e4d0413a5c53097e7bb0` |
| `target\release\xuong-xem.exe` (của người dùng) | 2026-12-10 14:03:39 — KHÔNG ĐỔI | 9.488.896 byte | `d316f751f15eaeaf20bcc08597f9cbeebf327eb32646d46980c79100f4314703` (trước = sau cả hai lần build) |

sha256 do người kiểm đợt 11 đo, phiên miền tự tính lại lúc 07:53: trùng.

Người kiểm độc lập (đợt 11) xác nhận trên exe release (log `kiem\anh_moi\kiem_dot11\exe_release.log`): `xuong.exe --help` mã 0; `xuong.exe xuat --dang glb gia a.glb` mã 0 (đầu tệp `glTF`); `--dang vrm` mã 0, `kiem-vrm` 0 lỗi 0 cảnh báo; đích có sẵn → mã 2; tên có `: * ? "` hoặc ký tự điều khiển → mã 2, không tạo tệp; `xuong luong luong/nguoi_khung.toml --ra <tạm>` mã 0; `xuong kiem cong --muc LOI-1.1` mã 0; `xuong-app.exe --help` mã 0 (hết `[tệp.glb]`); `xuong-app.exe x.glb` mã 2.

GD-8.1 trên exe release: test kịch bản chạy trong tiến trình (không trỏ được exe), nên người kiểm chạy tay bước tương đương: `xuong-app.exe --gia --mo du_an.xuong.json`, cửa sổ ẩn, chụp PNG 640x400 → mã 0, hai lần trùng byte, dự án khác ra ảnh khác (`kiem\anh_moi\kiem_dot11\exe_rel\gd81\`). Biên bản GD-8.1 vẫn ghi **truot** vì ảnh chuẩn chưa được người dùng duyệt.

## MỚI NHẤT (11) — giao diện dễ dùng + kiểm 6 việc bằng kịch bản ẩn (2026-12-15)

**Kết luận: giao diện làm được cả 6 việc không gõ lệnh, nhưng CHƯA demo được phần áo — hình áo hỏng, lỗi ở miền Vải (đã báo điều phối).**

Đã làm (thiết kế: `giao_dien_de_dung_2026-12-15.md`; sao lưu bản gốc: `giao_dien_sao_luu_2026-12-15/`):
- Mở không tham số → Antonia; nút "Mở…" (.npz, .xuong.json, .glb), "Lưu", "Xuất GLB…/VRM…" có hộp lưu + dòng báo kết quả; dòng trạng thái tiếng Việt, chữ 16 pt.
- Dáng người: 709 thanh tên Việt, 7 nhóm chính + Nâng cao, ô tìm theo đầu từ, "Về mặc định".
- Quần áo 3 bộ + "Cởi hết"; Tóc 2 kiểu + "Không tóc"; Biểu cảm 12 nút + 52 núm tên Việt; Chuyển động Đứng/Đi bộ.
- Chớp mắt, mắt nhìn theo (có nút). Mặt 52 núm ARKit dựng nền (`dung_mat_game`).
- Áo theo người bằng da thật của miền Vải (`mac_nghi_co_da`, LBS); tóc đung đưa theo khung (`TocSong`, nút bật/tắt, mặc định bật).
- Áo, tóc, biểu cảm vào tệp xuất: GLB 7,7 MB / VRM 6,1 MB, 3 primitive, 37 morph, VRM 17 preset + 37 tuỳ chỉnh, `kiem-vrm` 0 lỗi.
- Mở thẻ Biểu cảm → máy quay cận mặt; thẻ Tóc → cận đầu.
- Đường kiểm KHÔNG hiện cửa sổ: `XUONG_XEM_AN_CUA_SO=1` + `XUONG_KICH_BAN=<tệp>` (`kiem/anh_moi/giao_dien_2026-12-15/KICH_BAN.md`).

Số kiểm (debug, sau lượt sửa cuối): xuong-bang 128/0/1; xuong-app 298/0/8; cổng xem 32/32, gd 27/27; `xuong-xem.exe` sha256 không đổi.

Kiểm độc lập đợt 2 (release, cửa sổ ẩn; `kiem/anh_moi/giao_dien_2026-12-15/dot2/KET_QUA.md`): Mở ĐƯỢC (~1,6 s); Chỉnh dáng ĐƯỢC NHƯNG KHÓ; Mặc áo bấm được, HÌNH SAI cả 3 bộ; Tóc ĐƯỢC, hình có lỗi; Biểu cảm ĐƯỢC; Xuất ĐƯỢC. Mặc: công sở ~5,1 s, đồ chiến ~11,9 s, váy ~2,3 s; ~57 khung/giây đứng, 43–54 đi bộ. Sửa sau kiểm (ảnh `dot2_sua/`): xương tắt sẵn, ô tìm đầu từ, núm mặt tên Việt, trạng thái khi đi bộ, chữ ghi chú.

**Tồn chặn demo (miền Vải, app không vá):**
- `do_chien`: `mac_nghi` loại 4 mảnh ở `loc_manh_hong(&bo, kc, 1.0)` (bra_metal, material_6, panties, stocking) → còn 36 % đỉnh (`dot2/3g_chien_truoc.png`).
- `bo_cong_so`: mép rách, 87,3 % đỉnh cách thân > 5 mm (`dot2/3c_cs_truoc.png`); `vay_xanh_mu`: tay áo/nơ lơ lửng (đã biết).
- Đã loại lỗi phía app bằng số: test ignored `xuong-app/tests/chan_doan_ao.rs` (thân truyền = thân vẽ, lưới vẽ = đầu ra `mac_nghi_co_da`, lệch 0 mm).

Tồn miền Xem: tóc là dải bản to, có mảng tối khi chạy vật lý (pháp tuyến tính lại); mắt không lòng đen nên chưa xác nhận chớp/nhìn theo bằng ảnh; "Đang xuất…" chưa có ảnh chứng; cặp "Săn chắc (thân)"/"Săn chắc" còn cạnh nhau; áo/tóc màu phẳng; chưa nối xương mặt `gan_mat_game`/`lai_xuong_mat`; áo vật lý chưa nối (chờ bản ≤ 8 ms). Hộp thoại Windows thật + kéo-thả: **chờ người dùng thử tay lúc demo**.

**Cập nhật 2026-12-16 rạng sáng (sau mục trên):**
- **App tự tắt ở cửa sổ thật — ĐÃ CÓ GỐC, đã tránh:** Vulkan + cửa sổ thật trên RTX 4060 Ti bị mất thiết bị ("Unknown Unexpected error variant (driver implementation is at fault)"); panic `egui-wgpu renderer.rs:1095` chỉ là hậu quả. Ngoài màn hình: Vulkan chết 2/2 trước sửa, 7/7 khi ép `WGPU_BACKEND=vulkan`; DX12 sống 5/5. Sửa ở `xuong-ve/src`: `man_hinh.rs` (Windows, cửa sổ hiện → DX12 trước, tôn trọng `WGPU_BACKEND`; đường ẩn giữ backend cũ), `thiet_bi.rs` + `vong.rs` (mất thiết bị → in lý do, thoát mã 1, không panic), `cua_so.rs` (`XUONG_XEM_NGOAI_MAN_HINH=1` + `XUONG_XEM_THOAT_SAU=<giây>`: cửa sổ thật ngoài màn hình, không kích hoạt — đường kiểm mới, vì cửa sổ ẩn đã che lỗi này). Vulkan vẫn hỏng, chưa biết VkResult. Chưa thử cửa sổ trong màn hình (bị cấm).
- **Áo sau khi miền Vải sửa (đợt 3, 4; ảnh `kiem/anh_moi/giao_dien_2026-12-15/dot3/`, `dot4/`):** Đồ chiến DEMO ĐƯỢC (đủ 13/13 mảnh, mặc ~27 s); Bộ công sở CHƯA (mép váy, vai/cổ yếm, ủng tả tơi); Váy xanh CHƯA (tay áo/mũ lơ lửng; `ghep_vai_that::mac_ba_bo_len_antonia` vẫn trượt dòng 63). Vải lượt 3 không đổi ảnh tĩnh nào (trùng byte với dot3).
- **Nút "Áo đung đưa" (`AoNhanh`), mặc định TẮT:** `xuong-app/src/ung_dung_ao_song.rs` (161 dòng), `LenhXem::AoDungDua`; dựng nền ngay sau khi mặc, ô mờ khi chưa sẵn sàng. Mỗi khung bước đúng 1 lần (không tích luỹ giờ — bước bù gây vòng xoáy chậm). Release, đi bộ 60 khung: công sở p50 6,0 ms nhưng trung bình 73,5 ms (vọt ~120 ms vài khung một lần, chưa rõ nguyên nhân); váy p50 20,8 ms, lệch LBS tới 84,5 cm, CHƯA có ảnh váy; đồ chiến không có mảnh rộng nên y hệt LBS. Ảnh `…/ao_song/`: công sở bật mô phỏng chỉ ngang LBS, phía sau xù hơn chút.
- Số kiểm: xuong-bang 128/0/1; xuong-app 299/0/10 (2 test `kiem_gd_4_2` trượt lượt đầu do thư mục cũ trùng PID, chạy riêng 7/7); cổng xem 32/32, gd 27/27.

**LƯỢT CHỐT 2026-12-16 05:49 — miền Xem ĐỨNG YÊN từ giờ này** (sau khi Vải đứng yên 05:12):
- `ung_dung_ao_song.rs`: bỏ mẹo trượt 12 bước, dùng `AoNhanh::dat_lai` (161 → ~135 dòng; sao lưu `giao_dien_sao_luu_2026-12-15/chot/`). "Áo đung đưa" vẫn mặc định TẮT.
- Release cuối: `target/release/xuong-app.exe` dựng 05:40, sha256 `f9e34162080d0f7e45110ec5c92d4e65eaf812e6264f555400f1e8f264d3fa5d` (tự tính lại khớp); `xuong-xem.exe` không đổi.
- xuong-app 299/0/11; cổng xem 32/32, gd 27/27; `ghep_vai_that` (ignored) vẫn trượt dòng 63 váy xanh.
- Cửa sổ thật ngoài màn hình DX12, 130 s, Đồ chiến + tóc qua `--mo`: mã 0, 7398 khung, 56,9 khung/giây. Hoạt ảnh CHƯA phát được trên đường này (`--mo` không khôi phục `dang_phat`; kịch bản bấm chỉ chạy cửa sổ ẩn) → chỉ tư thế đi bộ tĩnh.
- Ảnh đợt 5 `kiem/anh_moi/giao_dien_2026-12-15/dot5/` + `KET_QUA.md`: Đồ chiến demo được cả 3 mặt; Bộ công sở mặt trước/bên tạm được, mặt SAU chưa (hở lưng, váy rách tả tơi, mảnh lơ lửng vai phải — kém hơn dot4); Váy xanh chưa cả 3 mặt. Bật Áo đung đưa: không bộ nào đẹp hơn, váy xanh kém hơn.
- Lỗi "đồ chiến chân xa mất quần/giày": không tái hiện (ảnh + số ở `…/chan_xa/`, test ignored `chan_doan_chan_xa.rs`); chỉ 1 ảnh debug cũ `ao_song/10_chien_bat_ben.png` bị thật, gốc chưa xác định.

**SAU LƯỢT CHỐT — 2026-12-16 07:00 (miền Xem đứng yên lại từ giờ này):** kịch bản bấm giả nay chạy được cả trên cửa sổ thật ngoài màn hình (`XUONG_XEM_NGOAI_MAN_HINH=1` + `XUONG_KICH_BAN`; sự kiện giả vào `egui::RawInput`, không chuột/phím thật; `chup` bị bỏ qua trên đường này). File: mới `xuong-app/src/kich_ban_cua_so.rs`, `kich_ban_buoc.rs`; sửa `kich_ban.rs`, `main.rs`, `lib.rs`, `hop_thoai.rs`, `ung_dung_ghep.rs` (sửa lỗi: đang phát Đi bộ mà bấm Xuất thì bị từ chối âm thầm). Sao lưu `giao_dien_sao_luu_2026-12-15/kb_cua_so_that/`. **Release mới nhất: dựng 06:28, sha256 `8a766aa96c4a06cc4a6de47539503b60265645e0dcdeb511e252d4bdb7add8e2`** (tự tính lại khớp). xuong-app 299/0/11; cổng xem 32/32, gd 27/27. Chạy DX12 ngoài màn hình, hoạt ảnh đi bộ ĐANG PHÁT + áo + tóc + đổi thẻ + bật/tắt Áo đung đưa + xuất: Đồ chiến 132,6 s / 7005 khung / mã 0; Bộ công sở 130,6 s / 7062 khung / mã 0; 0 dòng lỗi wgpu. Tệp xuất ở `kiem/anh_moi/giao_dien_2026-12-15/kb_cua_so_that/ra/`: `lan1_chien.glb` 6.869.300 B, `lan1_chien.vrm` 5.554.232 B (3 primitive, 199.428 đỉnh, 52 morph, 1 animation `di_bo`; VRM 17 preset + 52 tuỳ chỉnh; kiem-vrm 0 lỗi 0 cảnh báo), `lan2_congso.glb` 7.785.992 B. Ghi nhận chưa sửa: `tests/chan_doan_chan_xa.rs:25` hàm test 115 dòng > 100.

Bản release TRƯỚC đó (đã bị thay): 05:40 `f9e34162…fa5d`; trước nữa dựng 2026-12-16 02:27, sha256 `42ed1e01cdf42d8496ecf8b205527e9ff98860ddb1d445e35a446d6f500b3c3e` (gồm DX12, vải lượt 3, sửa `dot2_sua`, Áo đung đưa); 60 s cửa sổ thật ngoài màn hình mã 0. `xuong-xem.exe` không đổi.

## MỚI NHẤT (10) — bỏ code nhóm C + thử demo với Antonia thật (2026-12-14 đêm)

**Bỏ code nhóm C** (theo lời người dùng "Đồng ý xoá A–E"): chỉ bỏ 3 dòng — doc + `pub const CO_ANH_NHO: u32 = 128;` + dòng trống ở `crates/xuong-app/src/thu_vien_anh.rs:16-18` (grep 0 nơi dùng). Sao lưu: `ke_hoach/bao_cao/bo_sao_luu_2026-12-14/xem/crates/xuong-app/src/thu_vien_anh.rs`. Không đụng `gizmo_keo::huy`, `xuong-xem` cũ, nhóm F–J. Không còn dòng "chắc chắn" nào khác của miền.
Kiểm độc lập: diff đúng 3 dòng; `cargo check -p xuong-app --offline --all-targets` qua; cổng xem 32/32; cổng gd 25/27 lượt đầu (GD-3.2 và GD-2.3 trượt mã 101 lúc ~6 cargo miền khác chạy), cả hai chạy riêng `--muc` đạt ngay (10,9 s; 14,2 s) → nhạy tải, GD-3.2 là mục nhạy tải MỚI thấy. sha256 `target/release/xuong-xem.exe` giữ nguyên. Log: `kiem/anh_moi/bo_code_xem/`.

**Thử demo** (bản debug `target/debug/xuong-app.exe`, cửa sổ ẩn, lái bằng tệp `.xuong.json` + `--mo`, ~20 lần chạy không treo). Chi tiết + ảnh: `kiem/anh_moi/demo_2026-12-14/KET_QUA.md`.
- CHẠY THẬT: mở `--nguon …\newcharmorph\du_lieu\antonia_e.npz` (lên người nữ trưởng thành, đầu trọc, không áo); thanh trượt thân; da LBS/DQS/CoR (CoR phải đợi vài giây); đi bộ `di_bo`; `xuong xuat` GLB (có animation, 54 xương) và VRM (`kiem-vrm` 0 lỗi); bảng giao diện.
- DỮ LIỆU GIẢ: `--gia` (cột trụ); tóc (nửa quả cầu nâu lơ lửng trên đầu).
- HỎNG: 3 bộ `vay_xanh_mu`, `do_chien`, `bo_cong_so` — log `LOI tầng Vai lỗi: vay_xanh_mu: không có món đồ "vay_xanh_mu"`; kho vải của app chỉ có `tay_ao_gia`, `gang_tay_gia`.
- KHÔNG ĐỔI: mặt/52 núm trên Antonia (ảnh trùng từng điểm ảnh; xuất ra 0 morph target); góc `can_mat` không có hiệu lực ở xuong-app.
- CHƯA KIỂM: nút Xuất và Ctrl+S bấm thật trong app.
- Ghi chú: debug ~25–30 khung/giây, trễ 1–2,5 s mỗi lần tính; 709 thanh tên tiếng Anh; VRM báo meta giữ chỗ `CHO_NGUOI_DUNG` và 77 đỉnh bị cắt còn 4 xương/đỉnh.

## MỚI NHẤT (9) — đợt refactor chỉ đổi cấu trúc (2026-12-14 tối)

Lệnh: `lenh_refactor_2026-12-14.md`. Sao lưu: `refactor_sao_luu_2026-12-14/xem/`. Kiểm độc lập: `refactor_xem_kiem_doc_lap.md` — kết luận "chỉ đổi cấu trúc: đúng".
- `xuong-ve/src/phong.rs` 54 → 2 dòng (`pub use xuong_bang::phong::{bo_phong, cai_phong_chu}`); `xuong-ve/Cargo.toml` thêm đúng MỘT dòng `xuong-bang = { path = "../xuong-bang" }` (không vòng). Khác biệt duy nhất của bản bang: đọc phông một lần cho cả tiến trình (`OnceLock`); nơi gọi duy nhất trong ve là `giao_dien.rs:40`. Bản `xuong-xem` cũ không đụng (bản thứ 3 còn nguyên).
- Tách src: `kho_luoi.rs` 262 → 172 + `kho_luoi_bove.rs` 98; `ngoai_man.rs` 259 → 164 + `ngoai_man_chung.rs` 103; `canh_ve.rs` 259 → 165 + `canh_ve_ve.rs` 103. Đường dẫn công khai cũ giữ nguyên.
- Tách test (giữ tên target, mọi `#[test]` ở file gốc; danh sách test trước/sau trùng): ve `kiem_dot6_ve_a` 300 → 272+35, `kiem_xem_2_1_v2` 295 → 178+125, `kiem_xem_8_4` 294 → 213+90, `kiem_dot6_ve_b` 288 → 162+135; app `kiem_gd_xuat_nut` 300 → 247+64, `kiem_gd_4_1` 296 → 250+50, `kiem_gd_7_2` 290 → 208+92.
- Cổng sau refactor (máy rất bận vì các miền khác biên dịch): xem **32/32**; gd lượt đầu 25/27 — GD-6.1 chạy lại đạt; GD-2.3 (đo trễ, nhạy tải) trượt 2 lần qua cổng, đạt khi chạy thẳng cargo, và đạt qua cổng ở lần 3 (43 s, `refactor_xem/cong_gd_GD-2.3_lan3.log`). Không có lần nào cả 27 cùng đạt trong MỘT lượt. `xuong-xem.exe` release không đổi.
- Kịch bản demo: `kich_ban_demo_2026-12-14.md` (nháp, chưa mở app). Danh sách code bỏ được: `bo_duoc_xem_2026-12-14.md` (chưa xoá gì).

## MỚI NHẤT (8) — XEM-7.3 "lúc đạt lúc trượt" (2026-12-14 ~05:00, kiểm đợt 15)

- Điều phối báo miền Xuất thấy cổng XEM-7.3 thất thường. Chạy lại đúng lệnh cổng 5 lần + 5 biến thể (đảo thứ tự, 1 luồng, 16 luồng): **10/10 đạt**, 31–40 s, lúc có 0–7 cargo khác. KHÔNG tái hiện được lần trượt → chưa phân loại được; không sửa `src/`, test, ngưỡng.
- Biên bản XEM-7.3 thêm vòng 5 (`dat`, ghi rõ 10/10 và nghi vấn chưa có chứng cứ: máy bận nặng chạm hạn 1200 s, tranh GPU với test khác, trần NgoaiMan 8). Log: `kiem/anh_moi/kiem_dot15/`.
- Cần từ miền Xuất: nguyên văn dòng `panicked`/`FAILED` của lần trượt thì mới phân loại được.
- Ngoài miền: `xuong-kiem bien-ban` báo 1 file hỏng `LOI-NGUON-giayto.toml` (`ket_luan = "dat_co_ghi_chu"`, không hợp lệ) — của miền Lõi–nguồn, không sửa.

## MỚI NHẤT (7) — việc để sau, người dùng: "làm thôi" (2026-12-12 đêm, kiểm đợt 14)

1. **Máy quay cận mặt trong `xuong-xem`: đạt** (kiểm độc lập; ghi ở biên bản XEM-1.1 vòng 3, cổng XEM-1.1 đạt 130 s, đã thêm `--test may_quay_can --test kiem_can_mat`).
   - Interface: `MayQuay::can_mat(hop, ti_le)` (`crates/xuong-xem/src/ve/may_quay_can.rs`), `LenhCam::CanMat`. Dùng: `XUONG_XEM_GOC=can_mat` hoặc nút "Cận mặt".
   - Giả định (không có đặc tả gốc): đầu = 13 % trên cùng của hộp bao, đầu chiếm ~70 % chiều cao khung, nhìn chính diện; KHÔNG dùng xương đầu.
   - Thử: người khung của dự án (`luong/ra/nguoi_khung/nguoi_khung.glb`) → thấy đủ mặt, đầu ~72 % khung (`kiem/anh_moi/kiem_dot14/can_mat_nguoi_khung.png`). 4 ảnh chuẩn góc cũ trùng byte. `target/release/xuong-xem.exe` không đổi (sha256 `d316f751…4703`) — tính năng mới chỉ có ở bản debug cho tới khi người dùng cho dựng lại release.
   - Giới hạn (lỗi nhẹ): tay dang/giơ lệch một bên hoặc vật cao hơn đầu (mũ, tay giơ) làm mặt lệch khỏi khung; khung dọc 9:16 vừa khít; model giả (ống cong) không có đầu nên ảnh cận mặt của nó chỉ thấy nền.
   - Cổng toàn miền xem chạy lại sau thay đổi: **32/32 đạt** (`kiem/anh_moi/kiem_dot14/cong_xem.log`).
2. **Giấy tờ GD-8.1:** `mo_ta` trong `kiem/cong/gd.toml` đã bỏ chữ "CHƯA"/"TRƯỢT cho tới khi xong", ghi "ĐẠT 2026-12-12"; lệnh và ngưỡng không đổi.
3. **Mục bỏ/gộp của miền** (`ke_hoach/bao_cao/xem_gd_muc_bo_gop.md`): 5 mục, đều XEM. Gộp và mục nhận đã đạt: XEM-1.2 → DA-1.2, XEM-1.3 → XUAT-8.1, XEM-2.2 → KIEM-1.5, XEM-3.1 → XUAT-8.2. Thật sự chưa làm: 0. Bỏ có lý do: XEM-8.2 (→ DA-1.9, người dùng đã bỏ; mở lại ~1 agent-lượt). Việc để sau khác: 15 lỗ hổng phép thử ~6–7 agent-lượt; lỗi nhẹ tồn ~5 agent-lượt (khó nhất: cửa sổ ẩn thỉnh thoảng treo).
4. **Đề xuất xoá** (`ke_hoach/bao_cao/xem_gd_de_xuat_xoa.md`, CHƯA xoá gì): 21 dòng, ~580 MB; "chắc" ~38 MB (nháp, ảnh ứng viên lặp, `scratch_run.log`), "nên hỏi" ~540 MB (thư mục bằng chứng biên bản cũ `kiem_dot2–4`, `kiem_xem_1_4/bin`…, `main.rs.cho`). Crate `xuong-xem` cũ KHÔNG xoá được: còn được `xuong-ve`, cổng XEM-0.x, exe người dùng và gói phát hành dùng.

## MỚI NHẤT (6) — XEM-8.1 ĐẠT theo cách đo mới (2026-12-12 chiều, kiểm đợt 13)

**Cổng xem 32/32, gd 27/27.** 343 biên bản, 0 hỏng.

XEM-8.1: **dat** (biên bản vòng 4), ngưỡng 10 % KHÔNG đổi; chỉ đổi cách lấy số theo quyết định người dùng ("Có, lấy min 5 lượt"): cũ = mỗi lần một lượt 10 s; mới = mỗi lần lấy lượt nhanh nhất trong 5 lượt 10 s.

| Lượt đo (bốn số: khung/giây, gắn da, ghi GPU, vẽ) | Tiến trình cargo/rustc | vsync lệch % | không vsync lệch % |
|---|---|---|---|
| Người đo 15:21 | 2–6 (một lượt nhảy 29) | 0,0 / 0,0 / 3,7 / 2,2 | 0,7 / 0,0 / 4,0 / 1,7 |
| Người kiểm 15:27 | 0–4 | 0,0 / 0,0 / 6,7 / 8,0 | 0,9 / 5,6 / 3,7 / 7,7 |
| Lúc máy bận (sáng) | 7–17 | 0,0 / 3,4 / **10,6** / **10,2** → trượt | 0,5 / 0,0 / 4,0 / 1,6 |

Phải nói rõ: kết luận đạt chỉ đúng khi máy rảnh/vừa; lúc máy bận cách mới vẫn trượt sát ngưỡng. Nếu so lượt-với-lượt như cách cũ thì chính hai log máy rảnh vẫn lệch tới 15,8 % và 14,0 %. Hệ quả của cách mới: mỗi kiểu chỉ còn 1 cặp so (trước 3 cặp). Khung/giây lấy lượt cao nhất là tác giả tự chọn (lệch ≤ 0,9 % ở mọi cách tính).

Log: `crates/xuong-ve/tests/dl/do_min5.txt` (lượt người kiểm), `do_min5_lan_do_1521.txt`, `do_min5_may_ban.txt`. Lỗi nhẹ: chú thích đầu `kiem_xem_8_1.rs` ghi sai đường dẫn log. Chữ cũ GD-8.1 trong `kiem/cong/gd.toml` đã sửa câu về ảnh chuẩn (phần đầu mô tả còn chữ "CHƯA").

## MỚI NHẤT (5) — ảnh người dùng duyệt + kiểm đợt 12 (2026-12-12 sáng)

Cổng: **gd 27/27** (GD-2.3 đỏ lượt chung do máy tải, chạy riêng đạt); **xem 31/32** (chỉ XEM-8.1). 338 biên bản, 0 hỏng.

Người dùng duyệt ảnh (điều phối hỏi "Bạn duyệt 13 ảnh vừa gửi làm ảnh chuẩn chứ?" → nguyên văn: **"Duyệt cả 13"**, 2026-12-12). 4 ảnh của miền đã chép đúng byte thành ảnh chuẩn:

| Ảnh chuẩn | Từ `cho_duyet/` | sha256 | Lệch khi vẽ lại (ngưỡng 0,5 %) |
|---|---|---|---|
| `kiem/anh_chuan/xem/xem_4_1_den_3.png` | `xem_4_1_den_3_v3.png` | `3451b842…9b93` | 0,0000 % |
| `kiem/anh_chuan/xem/xem_5_1_toc_soi.png` | `xem_5_1_toc_soi_v3.png` | `c7ed4bb5…eb06` | 0,0000 % |
| `kiem/anh_chuan/xem/xem_5_3_vai.png` | `xem_5_3_vai_v3.png` | `320f25b9…090c` | 0,0000 % |
| `kiem/anh_chuan/gd/gd_8_1_kich_ban_gia.bmp` | `gd_8_1_kich_ban_gia_v2.bmp` | `47277fae…9a8d` | 0,0863 % |

- XEM-4.1, XEM-5.1 (ghi chú: tóc sợi còn là khối đều, chưa có lọn), XEM-5.3: **dat**, cổng đã chạy test so ảnh (`den`, `vl_toc_soi`, `vl_vai`).
- **GD-8.1: dat** (đủ 5 tiêu chí: kịch bản 0 lỗi, DuAn cuối đúng, ảnh 0,0863 %, 3,37 s ≤ 20 s, có `kich_ban.rs`). Chạy trên tầng giả, đúng thứ người dùng duyệt.
- Phản chứng: phép so ảnh trượt thật khi nhiễu 0,8 %, ảnh cảnh khác, thiếu tệp; DuAn khác lệch 5,08 %.
- Lỗi nhẹ: mô tả cổng GD-8.1 trong `kiem/cong/gd.toml` còn chữ "ảnh chuẩn chưa duyệt"; `kich_ban.rs` ghi thêm ảnh ứng viên mỗi lần chạy vào `kiem/anh_moi/gd_8_1/`.

**XEM-8.1 — lượt đo thử theo cách mới (máy BẬN, 7–17 tiến trình cargo/rustc): vẫn TRƯỢT sát ngưỡng.** Min 5 lượt: vsync lần 1 = ghi GPU 0,042 ms, vẽ 0,967 ms; lần 2 = 0,047 / 1,077 → lệch 10,6 % / 10,2 % (ngưỡng 10 %). Không vsync: lệch 0,5 / 0,0 / 4,0 / 1,6 % → đạt. Chưa kiểm độc lập, biên bản chưa đổi; đo chính thức chờ máy rảnh (`bash crates/xuong-ve/tests/dl/chay_do_min5.sh`).

## MỚI NHẤT (4) — quyết định người dùng sáng 2026-12-12

- **ffmpeg, dọn file tải hỏng:** người dùng cho xoá; phiên điều phối đã xoá 3 file trong `xuong\ngoai\ffmpeg\`: `ffmpeg-master-latest-win64-gpl.zip` (3.993.600 byte), `checksums.sha256` (5.296 byte), `ffmpeg-release-essentials.zip.sha256` (2.967 byte). Miền kiểm sau xoá: bản đúng `ffmpeg-master-latest-win64-gpl_lan2.zip` còn, sha256 `f00d74ab…a978` khớp `NGUON.md`; cổng XEM-7.3 chạy từ `D:\` không đặt biến: **ĐẠT** (51,2 s). `NGUON.md` đã ghi "đã xoá".
- **XEM-8.1, đổi cách lấy số (người dùng: "Có, lấy min 5 lượt"), ngưỡng 10 % GIỮ NGUYÊN:**
  - CŨ: mỗi "lần chạy thật" = MỘT lượt đo 10 s; so từng cặp lần liên tiếp, lệch > 10 % thì trượt (log `kiem/anh_moi/kiem_dot5/log/do.txt`).
  - MỚI: mỗi "lần" = 5 lượt 10 s liên tiếp, thời gian (gắn da, ghi GPU, vẽ) lấy lượt nhanh nhất (min), khung/giây lấy max; so hai lần như cũ (`SO_LUOT_MIN = 5`, `crates/xuong-ve/tests/kiem_xem_8_1.rs`, log `tests/dl/do_min5.txt`, script `tests/dl/chay_do_min5.sh`).
  - Trạng thái: test đã sửa, CHƯA có số đo (máy bận). Đo chính thức + kiểm độc lập + biên bản chờ điều phối báo máy rảnh. XEM-8.1 vẫn ghi **truot** tới khi đó.
- Tiến trình treo PID 36472 đã tự hết; cổng gd cần chạy lại một lượt khi máy rảnh.

## MỚI NHẤT (3) — sửa gom 3 + 4, kiểm đợt 10 + 11 (2026-12-12, 04:30–07:50)

Cổng xem: **31/32 thực chất** (đợt 11: 30 đạt; XEM-6.1 đỏ do máy tải, chạy riêng đạt; XEM-8.1 vẫn trượt, không nới ngưỡng). Cổng gd: đợt 10 **27/27**; đợt 11 chỉ 10/27 vì **khoá liên kết, không phải lỗi code** (xem "VIỆC CHẶN" dưới). 338 biên bản, 0 hỏng. Không file > 300 dòng.

**VIỆC CHẶN, cần người dùng/điều phối:** tiến trình `target\debug\xuong-app.exe` PID 36472 (do test của người kiểm đợt 11 mở lúc 07:29, lệnh `--gia --mo khong_co_dau.xuong.json`, cửa sổ ẩn) bị treo và khoá tệp exe debug → mọi `cargo test -p xuong-app` lỗi liên kết. Lệnh tắt của agent bị bộ kiểm quyền từ chối; phiên miền không tắt thay. Tắt PID này xong cần chạy lại `xuong-kiem cong --mien gd`. Exe release không bị ảnh hưởng.

Đã sửa và đã kiểm độc lập (đều **dat**):
- Tên thiết bị Windows (AUX, COM1…) không còn treo nút Xuất; ký tự cấm trong tên → từ chối trước khi ghi (CLI mã 2).
- Xuất chạy nền (bấm 0,07–0,14 ms); bấm 5 lần ra 1 tệp; thoát app chờ luồng xuất tối đa 10 s.
- Nút Xuất không còn đè tệp: 16 luồng cùng tên → 16 tệp; trần 64 lần thử → lỗi rõ.
- CLI `--dang` mâu thuẫn đuôi → mã 2.
- Ảnh chờ duyệt không còn bị test ghi đè (md5 39 tệp không đổi).
- Mã sợi tóc theo danh tính: dời 1 mm giữ 100 % mã.
- `kiem_xem_2_1_v3` đỏ là lỗi thiết kế test (kho dùng chung toàn tiến trình), đã thêm khoá tuần tự; không phải lỗi bộ vẽ.
- ffmpeg/ffprobe tự tìm ở `ngoai\ffmpeg\*\bin\` từ mọi thư mục, không cần biến: XEM-7.3, XEM-7.2 đạt khi chạy từ `D:\`.
- `xuong-xem` `XUONG_XEM_CHUP=x.png` ghi PNG thật (điểm ảnh trùng BMP); đuôi lạ → cảnh báo + `.bmp`. Chỉ ở bản debug; exe release của người dùng vẫn bản cũ.
- `xuong-app x.glb` → mã 2 kèm thông báo; `--help` đã đúng.

Lỗi còn lại:
- **Vừa:** `xuong-app` chạy cửa sổ ẩn (`XUONG_XEM_AN_CUA_SO=1`) thỉnh thoảng treo ở lần chạy đầu (~1/6; có vsync thì hay gặp hơn; thêm `XUONG_XEM_KHONG_VSYNC=1` thì chạy). Chưa rõ nguyên nhân; chưa thử cửa sổ hiện hình. Chỗ nghi: `xuong-ve/src/cua_so.rs:30,97`, `man_hinh.rs:33`. Chỉ ảnh hưởng kiểm tự động, CHƯA sửa.
- Chưa chứng minh bằng exe thật: `xuong-app x.xuong.json` trần = `--mo` (mức phân tích đối số thì đạt).
- `den.rs`: cường độ ∞ = đèn tắt (giữ hợp đồng test kiểm cũ).

Rà soát toàn miền: `kiem\anh_moi\kiem_dot10\RA_SOAT.md` — 53 mục: 50 dat, 2 trượt (XEM-8.1, GD-8.1), 5 mục khung (XEM-0.1–0.3, GD-0.1, 0.2) không có biên bản; 16 dòng "đạt nhưng còn chờ"; 15 lỗ hổng tiêu chí chưa có phép thử (đáng kể: ngưỡng thời gian chỉ chấm ở release còn cổng chạy debug; XEM-2.1 so ảnh cửa sổ với ngoài màn hình chưa có test; `bam_nguon` GD-4.1 chưa tính; chuột thật winit→egui và DPI ≠ 100 % chưa test; GD-7.4 "nhìn theo, chớp" chưa nối; app chưa mở GLB mà GD-7.2 ghi dat).

Tệp nháp không xoá (chờ người dùng): `xuong\scratch_run.log`; `kiem\anh_moi\kiem_dot10\{a,_bang_b.md,them_vong.py,g.glb,c.png}`; `%TEMP%\kiem11_nha_co_dinh`.

## MỚI NHẤT (2) — kiểm đợt 9 (2026-12-12, 03:10–04:15). Đọc phần này trước.

Cổng: **xem 31/32** (trượt XEM-8.1, chờ giờ máy rảnh); **gd 27/27**; cổng XUAT-7.1 đạt. Không lỗi mức vừa. Không file > 300 dòng.

| ID | Kết luận | Bằng chứng (người kiểm) |
|---|---|---|
| GD-9.1 lệnh `xuong xuat`, `xuong kiem` | dat (tầng giả) | `kiem_gd_9_1` 9/9; glb/vrm/web đọc lại được, VRM 0 lỗi; đích có sẵn → mã 2, byte cũ nguyên; 3 tiến trình cùng đích → đúng 1 thắng |
| GD-9.2 plugin `khung_rs.nguoi` | dat (tầng giả) | `kiem_gd_9_2` 7/7; luồng `luong/nguoi_khung.toml` ra GLB + VRM + json ghi "NGƯỜI GIẢ"; plugin Python còn (`nguoi_khung_py.toml`) |
| GD-3.6 bảng Cài đặt mới | dat | cửa sổ 120–1280 không tràn; nút Cách gắn da / Mô phỏng vải / Xuất GLB… / Xuất VRM… phát đúng lệnh |
| GD-7.5, 7.6 | dat (vòng 3) | toàn món lạ → lưới vải gỡ; tầng lỗi → xuất Err nêu tầng; VRM người có xương phụ: có ghi chú Ok, thiếu → lỗi có kiểu |
| XEM-5.1 | dat phần đo được; ảnh CHỜ DUYỆT | băm theo mã sợi: nhấp nháy khi nhích 0,05° còn 21,5 % / 12,4 % (trước 42,8 % / 83,0 %); xấu nhất 331 khung/s |
| Chụp tất định `xuong-xem` (cho KIEM-3.1) | dat ở bản debug | hai lần chạy cùng biến → ảnh trùng byte. Exe release của người dùng là bản CŨ (10/12 14:03, trước khi có code chụp tất định) → cần dựng lại, miền này KHÔNG đụng |

**Việc miền Xuất chờ — đã giao:** XUAT-7.1 (`khung_rs.rs`, luồng `khung_rs.nguoi`, dòng `XAC_NHAN_GD: 2026-12-12`); XUAT-7.3 (5 chỗ trống `HUONG_DAN.md` đã điền); XUAT-7.2 (lệnh `xuong xuat` có; exe giao diện: GD-8.1 đạt cổng, việc build release + đóng gói do miền Xuất). Tác giả GD-9 đã sửa thêm trong `xuong-cli`: `main.rs, kieu.rs, doi_so.rs, in_ra.rs, ung_dung.rs, Cargo.toml` (đăng ký lệnh) và `luong/nguoi_khung.toml` (đổi sang Rust, BỎ bước `jolteon.render`; bản cũ giữ ở `luong/nguoi_khung_py.toml`) — người kiểm chạy lại test các crate đọc luồng này: không vỡ.

**Cần miền Xuất sửa trong `HUONG_DAN.md` (ngoài đoạn của miền này):** dòng ~16–18, ~37 nói `xuong-app.exe <tệp.glb>` xem được GLB — app chưa mở GLB; "Việc 1 bước 4": luồng `nguoi_khung.toml` nay chạy Rust không cần Python, ví dụ `--bien "thanh=Breast big=1"` lỗi với nguồn giả, thiếu `--ra` sẽ ghi đè `luong\ra\nguoi_khung\` (dữ liệu test khác đọc); `VAI_TRO_CLI_CU.md` dòng 25 còn chữ chờ cũ.

**SỰ CỐ:** test tác giả `vl_toc_soi` đã GHI ĐÈ `cho_duyet/xem_5_1_toc_soi_v2.png` (bản v2 cũ mất; v2 nay trùng byte với v3). Ba test (`vl_toc_soi`, `den`, `vl_vai`) ghi đè ảnh `_v3` mỗi lần chạy — đang sửa thành "chỉ ghi khi chưa có". Không test nào ghi vào `kiem/anh_chuan/`.

**Ảnh chờ người dùng duyệt:** `xem_5_1_toc_soi_v3.png` (thay v2), `xem_5_3_vai_v3.png`, `xem_4_1_den_3_v3.png`, `gd_8_1_kich_ban_gia_v2.bmp`.

**Đang sửa gom (lỗi nhẹ đợt 9):** tên nhân vật trùng tên thiết bị Windows (AUX, COM1…) làm nút Xuất treo 177 s; nút Xuất chạy trên luồng giao diện; `--dang` mâu thuẫn đuôi tệp không báo; cảnh báo "người giả" không hiện ở bản in thường; mã sợi băm theo vị trí (nhấp nháy khi tóc động); câu `XUONG_XEM_CHUP` trong HUONG_DAN; 4 test kiểm mới chưa vào cổng.

## MỚI NHẤT (1) — kiểm đợt 7 + 8 (2026-12-12, 00:00–02:45). Phần này THAY các dòng cũ hơn ở bảng B bên dưới.

Cổng: **xem 31/32** (trượt XEM-8.1, chờ giờ máy rảnh); **gd 25/27** (trượt GD-9.1, 9.2 chờ miền Xuất). Không còn lỗi mức vừa. Không file nào > 300 dòng.

| ID | Kết luận | Số đo (người kiểm, đợt 8) |
|---|---|---|
| XEM-5.1 tóc sợi | dat phần đo được (tầng giả sợi); ảnh CHỜ DUYỆT | 100k sợi, ca xấu nhất 147 khung/s (ngưỡng 60); mật độ khi đổi 4× phân giải: tỉ số 1,01 (trước 3,36) |
| XEM-8.3 gắn da GPU | dat | lệch so `lbs` 2,4e-7 m (≤ 1e-5); 1M đỉnh 0,37 / 0,69 ms (≤ 1,5); chỉ số xương ngoài phạm vi → Err ở CPU |
| XEM-7.3 (và 7.2) | dat, ffmpeg thật | 60 ảnh → mp4 60 khung; chỉ cần `XUONG_FFMPEG` (ffprobe tự tìm cạnh); dãy ảnh thủng → Err |
| XEM-4.2 | dat, có so ảnh chuẩn | lệch 0,0418 % và 0,0219 % (ngưỡng 0,5 %) |
| XEM-4.3 | dat, có so ảnh chuẩn | lệch 0,0520 %, 0,0590 %, 0,0000 % |
| XEM-3.3, 5.2, 5.4 | dat, có so ảnh chuẩn | lệch 0,0000 % |
| XEM-4.1, 5.3 | dat; ảnh `_v3` CHỜ DUYỆT | — |
| GD-1.0, 1.1, 4.1 | dat (vòng mới sau đổi interface) | 1000 lệnh ngẫu nhiên hoàn tác hết → trùng ban đầu; lưu-mở-lưu trùng byte |
| GD-7.1 thân + khung | dat (nối thật `MayHinhNguoi`, dữ liệu giả) | panic trong máy người không còn làm kẹt tầng |
| GD-7.3 da | dat (tầng giả; nối thật bộ DA) | khung đủ p99 0,92 ms (≤ 20) |
| GD-7.4 mặt | dat (tầng giả) | trễ p95 2,49 ms (≤ 33) |
| GD-7.5 tóc + vải | dat ở TẦNG GIẢ (`KhoTocGia`, `KhoVaiGia`) | món lạ bị bỏ qua kèm ghi chú, cởi được |
| GD-7.6 động tác + xuất | dat (thân; tóc/áo CHƯA vào tệp xuất) | xuất khi đang tính → Err |
| GD-8.1 | cổng nay đạt (đã có `kiem_gd_7_1`, `kiem_gd_7_5`); ảnh chuẩn chờ duyệt | — |

**Đổi interface (điều phối quyết):** bỏ khoá `@da.cach_gan` / `@vai.mo_phong`; thay bằng `Lenh::DatCachGanDa(CachGanDa)`, `Lenh::BatMoPhongVai(bool)`, trường `DuAn.cai_dat` (`CaiDatTang`); tệp cũ có khoá `@` được di trú, giá trị lạ → `LoiApp::DinhDang`; `ApMau` không đụng cài đặt.

**Nguyên nhân 4 ảnh bóng/nền từng lệch 3,4 %:** cảnh thử bị ghim vật liệu màu đặc (`gia_ung_dung.rs`), không phải bộ vẽ. Đã sửa cảnh thử (`UngDungGia::moi_vat_lieu_that()`); ảnh chuẩn và ngưỡng KHÔNG đổi.

**Ảnh chờ người dùng duyệt** (`kiem/anh_moi/cho_duyet/`): `xem_5_3_vai_v3.png` (đề nghị duyệt), `xem_4_1_den_3_v3.png` (đề nghị duyệt), `xem_5_1_toc_soi_v2.png` (đủ làm ảnh hồi quy kỹ thuật, chưa phải tóc đẹp), `gd_8_1_kich_ban_gia_v2.bmp`. KHÔNG duyệt 4 ảnh `xem_4_2_*_v2`, `xem_4_3_*_v2` (bản màu đặc, chỉ để chẩn đoán).

**Còn chờ người thật / miền khác (chưa tính đạt toàn phần):** GD-7.1 mở mẫu ≤ 3 s với nguồn thật + `app_mac_dinh.png`; GD-7.3 ảnh khuỷu 120°; GD-7.4 rig mặt MAT + ảnh cười; GD-7.5 kho tóc/vải thật, tóc/áo theo tư thế (12/192 đỉnh áo xuyên thân 28,8 mm khi gập khuỷu, chờ VAI-3.5); GD-7.6 tóc/áo vào tệp xuất.

**Lỗi nhẹ mới (đang xếp vào lô kế):** `toc_soi.wgsl:60-67` hạt lấp lánh khi xoay máy (băm theo điểm ảnh; nên băm theo mã sợi); `ghep/toc_vai.rs:67-69` toàn món lạ → áo dự án trước còn hiện; `ung_dung.rs:155` tầng Xuong lỗi mà `xuat_tep` vẫn Ok bản cũ; cổng chưa gọi `kiem_gd_cai_dat`, `kiem_gd_dot8_sua`, `kiem_xem_5_1_nhap_nhay`; chưa có nút "Cách gắn da / Mô phỏng vải / Xuất…" trên bảng.

**Lô kế (đang làm):** nút giao diện 3 điều khiển + lệnh `xuong xuat`; truyền `ghi_chu['xuong_phu']` khi xuất VRM người 174 xương; việc miền Xuất chờ (XUAT-7.1 `khung_rs`, 7.2 exe bản cuối, 7.3 chỗ trống `HUONG_DAN.md`, KIEM-3.1 biến chụp tất định); lỗi nhẹ ở trên.

## A0. ffmpeg ĐÃ CÓ (2026-12-11 đêm; người dùng: "bạn tải đi"; điều phối tải và kiểm sha256)
- Bản BtbN win64-gpl (có `libx264`); nguồn và băm ghi ở `xuong\ngoai\ffmpeg\NGUON.md`.
- `XUONG_FFMPEG=D:\single-person-v4\xuong\ngoai\ffmpeg\ffmpeg-master-latest-win64-gpl\bin\ffmpeg.exe`
- KHÔNG chép, sửa, xoá gì trong `ngoai\ffmpeg\`. Miền không tự tải thêm gì.
- XEM-7.3 đưa vào lô đang làm (cùng lượt test và lượt kiểm độc lập của lô).

## A0b. ẢNH ĐÃ DUYỆT (người dùng: "tôi duyệt và đồng ý", 2026-12-11) — đã CHÉP sang `kiem/anh_chuan/xem/` (bản ứng viên giữ nguyên)
`xem_3_3_da.png` (từ `_v2`), `xem_5_2_toc.png` (từ `_v2`), `xem_4_2_bong.png`, `xem_4_2_bong_tren.png`, `xem_4_3_nen.png`, `xem_4_3_nen_khong_bong.png`, `xem_4_3_tiep_xuc.png`, `xem_5_4_mat.png` — 8 tệp (bảng A1 chỉ có 8 tên ghi "duyệt"). Phần so ảnh chuẩn của XEM-3.3, 4.2, 4.3, 5.2, 5.4 bật trong lô đang làm. CHƯA duyệt: vải, đèn, GD-8.1.

## A. CHỜ NGƯỜI DÙNG

### A1. Duyệt MỘT lần ảnh ứng viên trong `kiem/anh_moi/cho_duyet/` (16 ảnh; bản `_v2` thay bản cũ cùng tên, bản cũ giữ nguyên)
| Ảnh | Mục | Nhận xét của người kiểm độc lập | Đề nghị |
|---|---|---|---|
| `xem_3_3_da_v2.png` | XEM-3.3 da | hết chấm tối quanh mép, viền nhẵn | duyệt |
| `xem_5_2_toc_v2.png` | XEM-5.2 tóc | mép mịn, hết răng cưa; còn vài chấm sáng lẻ trên nắp tóc | duyệt |
| `xem_4_2_bong.png`, `xem_4_2_bong_tren.png` | XEM-4.2 bóng đổ | không lỗi | duyệt |
| `xem_4_3_nen.png`, `xem_4_3_nen_khong_bong.png`, `xem_4_3_tiep_xuc.png` | XEM-4.3 | không lỗi | duyệt |
| `xem_5_4_mat.png` | XEM-5.4 mắt | đẹp, không lỗi | duyệt |
| `xem_5_3_vai_v2.png` | XEM-5.3 vải | gần như y bản cũ; gợn chéo trong ô caro là vân của ảnh pháp tuyến thử (không phải lỗi lấy mẫu), ảnh không phân biệt được với moiré | CHƯA duyệt — cần đổi hoạ tiết ảnh thử rồi chụp `_v3` |
| `xem_4_1_den_3_v2.png` | XEM-4.1 đèn | nay có nền dải, sàn, bóng; sàn gần trắng nên 3 đèn màu chỉ ngả nhẹ | CHƯA duyệt — chụp `_v3` với độ rọi thấp hơn |
| `gd_8_1_kich_ban_gia_v2.bmp` | GD-8.1 | ống giả trên nền mới | chờ nhân vật thật |
| bản cũ: `xem_3_3_da.png`, `xem_5_2_toc.png`, `xem_5_3_vai.png`, `xem_4_1_den_3.png`, `gd_8_1_kich_ban_gia.bmp` | — | đã bị bản `_v2` thay | không duyệt |

### A2. Câu hỏi
1. **ffmpeg (XEM-7.3):** ĐÃ CÓ (xem A0) — không còn chờ người dùng; chấm trong lô đang làm.
2. **XEM-8.1:** giữ "truot", KHÔNG nới 10 %; chờ điều phối báo khung giờ máy rảnh để đo lại. Đã chuẩn bị sẵn dòng đo không-vsync riêng (`bo_do.rs`, `do_on_dinh.rs`); tiêu chuẩn chưa đổi.

## B. Bảng trạng thái

Lệnh kiểm chạy từ `D:\single-person-v4\xuong`; `T(x)` = `cargo test -p <crate> --offline --test x`. Biên bản ở `kiem/bien_ban/<ID>.toml`.

### B1. XEM
| ID | Trạng thái | Lệnh kiểm | Kết quả | Biên bản |
|---|---|---|---|---|
| XEM-0.4 | đạt (vòng 2) | `cargo test -p xuong-xem --offline --no-fail-fast` | 0 failed; 120 bản hỏng → 0 panic | có |
| XEM-0.5 | đạt | `T(kiem_xem_0_5)` (xuong-xem) | ok | có |
| XEM-1.0 | đạt | `cargo test -p xuong-ve --offline --lib` | ok | có |
| XEM-1.1 | đạt | chụp 4 ảnh 2 lần | 12 phép so, 0 lệch | có |
| XEM-1.4 | đạt | `cargo test -p xuong-ve --offline` | 4 ảnh chuẩn lệch 0,0000 % | có |
| XEM-2.1 | đạt (vòng 4) | `T(kiem_xem_2_1_v3)`, `T(kiem_xem_2_1_v2) -- --include-ignored` | `ok. 3 passed`, `ok. 7 passed`; lưới bị tự dọn → `Err` rõ | có |
| XEM-2.3 | đạt | `T(kiem_xem_2_3)` | mip 4096² 42,7 ms (≤ 150) bản tối ưu | có |
| XEM-3.2 | đạt | `T(kiem_xem_3_2)` | 98,20 % đỉnh ≤ 5° | có |
| XEM-3.3 | đạt (trừ ảnh chuẩn chờ duyệt) | `T(kiem_xem_3_3)` | `ok. 4 passed`; 9 cặp thông số xấu ≡ bản sạch | có |
| XEM-4.1 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_4_1)` | `ok. 4 passed`; xám 18 % → 118 | có |
| XEM-4.2 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_4_2)` (+ `--release`) | `ok. 4 passed`; lượt bóng 0,149 ms (≤ 1,5) | có |
| XEM-4.3 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_4_3)` | `ok. 3 passed`; tiếp xúc tối 5,4 % / 0 % | có |
| XEM-5.1 | CHƯA LÀM | — | — | — |
| XEM-5.2 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_5_2)`, `T(kiem_nhom_anh_vl)` | `ok. 3 passed`, `ok. 2 passed` | có |
| XEM-5.3 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_5_3)` | `ok. 2 passed` | có |
| XEM-5.4 | đạt (trừ ảnh chuẩn) | `T(kiem_xem_5_4)` | `ok. 3 passed`; mống dời 8,05 px | có |
| XEM-6.1 | đạt | `T(kiem_xem_6_1)` | chọn đúng 100/100 | có |
| XEM-6.2 | đạt (vòng 2) | `T(kiem_xem_6_2)`, `T(kiem_xem_6_2_v2)` | `ok. 6 passed; 1 ignored`, `ok. 3 passed`; ảnh chuẩn lệch 0,0523 % | có |
| XEM-7.1 | đạt | `cargo test --release … --test kiem_xem_7_1` | 4K 397–455 ms (≤ 1 s) | có |
| XEM-7.2 | đạt | `T(kiem_xem_7_2)` | quay 1280×720 9,6 ms/khung | có |
| XEM-7.3 | **chưa kiểm** (thiếu ffmpeg) | — | xem A2.1 | truot |
| XEM-8.1 | **trượt** (vòng 2) | `T(kiem_xem_8_1)` | `FAILED. 3 passed; 1 failed`; xem A2.2 | truot |
| XEM-8.3 | CHƯA LÀM | — | — | — |
| XEM-8.4 | đạt (trừ phần người thật) | `T(kiem_xem_8_4)` | đổi 10 % đỉnh → ghi 10,00 % | có |
| XEM-99.1 | đạt (vòng 2) | `target/debug/xuong-kiem.exe cong --mien xem` | 32 cổng: 28 đạt, 4 trượt đúng quy ước (5.1, 8.3, 7.3, 8.1) | có |

### B2. GD
| ID | Trạng thái | Lệnh kiểm | Kết quả | Biên bản |
|---|---|---|---|---|
| GD-1.0, 1.1, 1.2, 2.1, 2.2 | đạt | `T(kiem_gd_<số>)` | ok | có |
| GD-2.3 | đạt (tầng giả; phần người thật chờ miền khác) | `T(kiem_gd_2_3)` (xuong-app) | `ok. 3 passed`; trễ p50 33,5 / p99 50,6 ms (ngưỡng 61,3); cổng có một lần trượt khi máy tải, chạy lại đạt | có |
| GD-3.1, 3.2, 3.3, 3.6 | đạt | `T(kiem_gd_3_<n>)` (xuong-bang) | ok; 60 thanh p50 0,155 ms bản tối ưu | có |
| GD-3.4 | đạt (vòng 2) | `T(kiem_gd_3_4)`, `T(kiem_gd_3_4_v2)` | `ok. 9 passed`, `ok. 2 passed` | có |
| GD-3.5 | đạt (vòng 2) | `T(kiem_gd_3_5)`, `T(kiem_gd_3_5_v2)`, `T(kiem_gd_3_5_treo)` | `ok. 10 passed`, `ok. 2 passed`, `ok. 2 passed` | có |
| GD-4.1 | đạt | `T(kiem_gd_4_1)` | ok | có |
| GD-4.2 | đạt (vòng 2) | `T(kiem_gd_4_2)`, `T(kiem_gd_4_2_v2)` | `ok. 7 passed`, `ok. 3 passed`; tệp lạ 15/15 còn nguyên | có |
| GD-5.1, 6.1, 7.0 | đạt | `T(kiem_gd_5_1)`, `T(kiem_gd_6_1)`, `T(kiem_gd_7_0) -- --include-ignored` | ok | có |
| GD-7.1, 7.3–7.6 | CHỜ MIỀN KHÁC (trait NGUON/DA/MAT/TOC/VAI/DONG) | — | — | — |
| GD-7.2 | đạt (tầng giả; phần GLB chờ `xuong-glb`) | `T(kiem_gd_7_2)` | `ok. 4 passed`; chọn xương 2962/2962; gizmo ≤ 0,5° | có |
| GD-8.1 | **trượt** (chờ GD-7.1/7.5 + ảnh chuẩn) | `T(kiem_gd_8_1)` | `ok. 2 passed` ở tầng giả;  cổng đã sửa, nay trượt đúng cho tới khi có `kiem_gd_7_1`, `kiem_gd_7_5` | truot |
| GD-9.1, 9.2 | CHỜ miền Xuất và kiểm thử | — | — | — |

Tổng cổng `--mien gd`: 27 cổng, 19 đạt, 8 trượt (7 chưa làm đúng quy ước + GD-2.3 chập chờn khi máy tải).

Lượt test 1 (toàn bộ): `kiem/anh_moi/luot_test_1/KET_QUA.md`. Log + ảnh thử đợt kiểm 5: `kiem/anh_moi/kiem_dot5/`.

## C. Sau lượt sửa gom (kiểm đợt 6: 13/13 điểm đã sửa đều đạt; KHÔNG còn lỗi mức vừa)

### C1. Đã sửa và đã kiểm độc lập
Nền chọn tường minh (`Nen::TroiCu`, `NEN_KIEM_CU` cho test ảnh chuẩn cũ, `NEN_APP` cho app; app đặt `nen: NEN_APP`, `san: true`); sampler anisotropy 16 + tóc alpha-to-coverage; da hết chấm mép tối (mặt sau + MSAA) và uv suy biến; ACES kẹp `ACES_TOI_DA`; ảnh nạp muộn (thế hệ kho ảnh); `ngoai_man` lưới bị tự dọn → `Err` rõ, thu hồi kho ít dùng nhất; gizmo sát cạnh (sai TB 0,0036°), kéo 0 px = đơn vị chính xác; gizmo theo máy quay hiện tại sau nút góc nhìn/"Vừa khung" (80,0 px, nắm 7/7); nhấn-thả không tạo bước hoàn tác rỗng; chỉ Space trần bật Phát/Dừng; cổng GD-8.1 nay trượt đúng. 4 ảnh chuẩn cũ vẫn trùng byte; ảnh chuẩn gizmo lệch 0,0523 %.

Lượt test 2: `kiem/anh_moi/luot_test_2/KET_QUA.md` — xuong-ve 43 ok/1 đỏ (chỉ `kiem_xem_8_1`, đã biết), xuong-bang 22/0, xuong-app 40/0 (sau sửa kéo 0 px), xuong-xem 21/0. Kiểm đợt 6: `kiem/anh_moi/kiem_dot6/`; test mới `kiem_dot6_ve_{a,b,c}.rs`, `kiem_dot6_app.rs`, `kiem_dot6_bang.rs`. Biên bản cập nhật vòng mới: XEM-2.1 (vòng 4), 3.3, 4.1, 4.3, 5.2, 5.3, 6.2, 99.1, GD-3.5, GD-7.2 = dat; XEM-8.1, GD-8.1 = truot.

Cổng: xem 32 cổng, 28 đạt, 4 trượt đúng quy ước (5.1, 7.3, 8.1, 8.3). gd 27 cổng: trượt đúng quy ước 8 (7.1, 7.3–7.6, 8.1, 9.1, 9.2); GD-2.3 chập chờn khi máy tải nhiều cargo (lượt test 2 đạt, lượt kiểm 6 trượt một lần).

### C2. Lỗi nhẹ còn tồn (chưa giao ai)
- `vat_lieu.rs:178`: `Nen::default()` vẫn là `TroiCu` (vì test kiểm `kiem_xem_1_4` dùng mặc định) → `Canh::default()` rơi vào đường cũ; app đã đặt tường minh nên không ảnh hưởng.
- `chung.wgsl:141`: mã hoá sRGB trước MSAA resolve → mép MSAA/tóc mảnh tối hơn đúng (50 % ra 124 thay vì ~186).
- `den.rs:52`: `cuong_do = ∞` bị đổi thành 0 (ra đen), không nhất quán với phần kẹp ACES.
- `ngoai_man.rs:150`: trần 8 kho; ứng dụng thứ 9+ gọi vòng tròn phải tự tải lại lưới khi nhận `Err`.
- `gizmo_keo.rs` (`tim_goc`): vòng nhìn đúng cạnh (cos ≤ ~0,002) với bước chuột thô còn sai tới 8,79° — mơ hồ hình học cố hữu.
- `ung_dung_chon.rs:29`: sau cuộn chuột gizmo lệch cỡ (zoom ×0,8: 100 px, nắm 1/7) cho tới sự kiện chuột kế tiếp — cần `xuong-ve/src/cua_so.rs` báo máy quay đổi.
- `chon.rs:96`: kéo ra rồi về đúng điểm nhấn vẫn tạo 1 bước hoàn tác (xoay dư ~4,5e-8).
- GD-2.3: cổng chập chờn khi máy tải.
- Cũ: nhãn "(debug)" in sai trong `kiem_gd_3_2`, `kiem_xem_2_3` khi chạy `--release`; XEM-8.4 đổi 10 % đỉnh rải rác ghi 99,3 % bộ đệm; XEM-0.4 nút gạt trùng tên bị gộp; XEM-3.2 không tách đỉnh như MikkTSpace; GD-2.2 huỷ ở mức tầng.
- File `src/` trên đích 200 (dưới 300): xuong-ve `bo_do.rs` 264, `ngoai_man.rs` 259, `canh_ve.rs` 256, `kho_luoi.rs` 249, `gizmo_keo.rs` 218, `ve_vl.rs` 201; xuong-app `tang.rs` 227, `ung_dung.rs` 216. Không file nào > 300.
- File kế hoạch `06_xem_giao_dien.md` cần cập nhật tên: `canh_gia` → `luoi_gia` + `UngDungGia`; `do.rs` → `bo_do.rs`.

### C3. Mục chưa làm
XEM-5.1, XEM-8.3; GD-7.1, 7.3–7.6 (chờ trait miền khác); GD-9.1, 9.2 (chờ miền Xuất và kiểm thử); xem GLB thật (chờ `xuong-glb`); phần "người thật" của XEM-8.4, GD-2.3; ảnh `_v3` cho vải và đèn.

## D. Đã quyết (2026-12-11; nguồn: điều phối, người dùng uỷ quyền "theo đề nghị của bạn cả các câu, nếu k biết làm thì hỏi codex")
1. Lớp `phu_kien` cho mặc nhiều món; các lớp khác mỗi lớp một món.
2. `tu_luu` giữ 20 tệp mới nhất, chỉ xoá tệp khớp đúng mẫu tên tự lưu (có test). Luật "không xoá" vẫn áp cho agent, kể cả ảnh nháp mình tạo.
3. Bin giữ tên `xuong-app` tới cuối dự án; crate `xuong-xem` cũ để nguyên.
4. Ảnh gizmo XEM-6.2: người dùng "Duyệt" → `kiem/anh_chuan/xem/xem_6_2_gizmo.png`; không chụp lại.
5. `xuong-app` được phụ thuộc `xuong-anh`.
6. Phơi sáng mặc định 0,7232 (`PHOI_SANG_MAC_DINH`); chấm xám 18 % → 118 ± 3 ở phơi sáng mặc định.
7. XEM-7.3 "chưa kiểm" cho tới khi có ffmpeg.
8. Không hoàn tác nền mới; test ảnh chuẩn cũ ghim tham số bằng hằng có tên (`NEN_KIEM_CU`, `vl_kiem_cu`); nền/sàn mới có ảnh chuẩn riêng; ảnh ứng viên gom `kiem/anh_moi/cho_duyet/` để duyệt một lần.
9. GD-9.1, 9.2 chờ miền Xuất và kiểm thử.
10. `--release` chỉ dạng `cargo test --release -p <crate> --offline --test <tên>`; ngưỡng thời gian chấm bằng bản tối ưu.

Mục đã bỏ/chuyển miền: XEM-1.2 → DA-1.2; XEM-1.3 → XUAT-8.1; XEM-2.2 → KIEM-1.5; XEM-3.1 → XUAT-8.2; XEM-8.2 → DA-1.9.

Vi phạm đã ghi nhận: 2 agent tự xoá ảnh nháp do chính chúng tạo; agent tóc/vải/mắt có lúc chạy 2 cargo cùng lúc. Không đụng file khác.

## E. Kết quả dọn file test > 300 dòng
Đã tách xong (2026-12-11), giữ tên file test gốc, tên hàm test, ngưỡng; hàm trợ giúp sang `tests/<tên>/tro_giup.rs`, thân vài test dài sang `tests/<tên>/bai.rs`. Không file `.rs` nào của miền còn > 300 dòng.

| File | Dòng trước → sau | Số test trước/sau | Kết quả sau tách |
|---|---|---|---|
| `xuong-ve/tests/kiem_xem_6_2.rs` | 351 → 261 | 7 / 7 | `ok. 7 passed` (`--include-ignored`) |
| `xuong-bang/tests/kiem_gd_3_5.rs` | 318 → 209 | 10 / 10 | `ok. 10 passed` |
| `xuong-bang/tests/kiem_gd_3_6.rs` | 366 → 238 | 9 / 9 | `ok. 9 passed` |
| `xuong-app/tests/kiem_gd_5_1.rs` | 330 → 216 | 8 / 8 | `ok. 8 passed` |
| `xuong-app/tests/kiem_gd_7_0.rs` | 333 → 197 | 6 / 6 | `ok. 6 passed` (`--include-ignored`) |
