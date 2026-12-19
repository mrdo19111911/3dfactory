# Handoff PHIÊN TÓC (miền tóc của app `xuong` = "3Dfactory", ra bản 1812h). Cập nhật 2026-12-19 12:20 (giờ máy)

Phiên cha (điều phối): `local_61d18044-0618-4722-8f96-f501ee8d760d`; ghi chú của nó `d-single-person-v4-xuong.md` CHỈ ĐỌC. Chỉ báo cha khi xong đợt /
cần đổi tiêu chuẩn / đóng miền. Bản 1812g đã tắt: KHÔNG mở lại (người dùng bảo "Không cần").
Brief gốc: VIỆC 1 chốt thuật toán đặt tóc (XONG), VIỆC 2 viết mã + dựng `xuong-app-1812h.exe` (test một lượt, review một lượt, thử ẩn, hỏi rồi mới
mở), VIỆC 3 lọn tóc mịn (người dùng chọn "Thêm lớp sợi"; KHÔNG vào 1812h, đã nói), VIỆC 4 nợ.

## CÁCH LÀM VỚI NGƯỜI DÙNG (bắt buộc)
BÀN thuật toán với họ trước, họ dẫn từng bước, trả lời ngắn + số; họ rành toán; chuẩn của họ: lệch 1–2 mm là ĐẠT. Lời đời thường, không tên tệp /
mã; câu hỏi gom MỘT lượt ≤ 4 câu, kèm ảnh. Không xoá tệp khi chưa hỏi. Bản mới phải HỎI rồi mới mở.

## ĐÃ CHỐT (người dùng: "Lấy cách này"; "nghe chừng có vẻ thuật toán này có vẻ ổn")
Đặt tóc 1812h = CHỒNG THEO MẮT + CHIẾU XUYÊN TÂM. Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TOC_TEP.md` mục **G-9** (thay G-8; có mục "SỬA sau
review"; cổng (a) hai mức: lưới mịn ≤ 0,5 mm, mặc định ≤ 0,75 mm), `GIAO_DIEN_TOC_PHONG.md` mục "P-4 sửa theo G-9". Sao lưu `giao_dien_sao_luu_2026-12-15/
g9_hop_dong/`. Hằng "s8 lưới 3": bước 3°, σ 8°, σ rộng 12°, lọc 5 mm, kẹp 25 mm, gần / xa 40 / 80 mm, y tắt 0,60 / 0,85.

## TRẠNG THÁI MÃ (đều XONG; sao lưu ở `giao_dien_sao_luu_2026-12-15/<g9_loi|g9_app|g6_lam_sac|g9_moc|g9_muc_nen|g9_cong|g9_sua|g9_test_dau_mau>/`)
- Lõi `crates/xuong-toc/src/{xuyen_tam.rs, can_dau_mau.rs}`; app `crates/xuong-app/src/ghep/{toc_xuyen_tam.rs, chan_toc.rs, toc_that.rs, toc_tep.rs,
  toc_vai.rs, mod.rs}`, `kieu_ghep.rs`, `ung_dung_chay.rs`, `lam_sac.rs`, `canh.rs` (đúng 300 dòng); mốc mắt `ngoai/makehuman_toc/glb/
  dau_mau_makehuman.moc.toml`; mức nền `toc_tep/chan_toc.toml` SINH LẠI theo G-9 (trung vị họ 3,9 mm; 14 kiểu luật 2 trong 50 ± 2 mm; 4 kiểu mái vượt
  trần 40 giữ 3,9: `mh_punkduck_alpha7_long2`, `…_long`, `mh_bob01`, `mh_bob02`; 2 kiểu cũ = 0).
- CỔNG G-9 trên mã thật (67 kiểu, Antonia; `_log/dot_1812h/om_dau/cong_g9_tom.txt`, tôi đã đọc): Δy +15,32 mm; lệch da đầu 0,64 / 1,71 / 3,01 mm; Lip
  0,475; lật 3249 → 2213; đẩy loại a 13525 → 5140; `ho_fit` ≥ 1 %: 9 → 1, ≥ 3 % ngoài nhóm vốn hở: 1 → 0; áp 0,33 ms; bảng ~96 ms (trước gom sửa);
  kho trùng bit 67/67. Đầu to / nhỏ cũng đạt. Chạy lại sau gom sửa: vẫn đạt.
- Review: không lỗi nặng (`dot_1812h_toc/review_g9.txt`). Gom sửa V1–V4 XONG (tôi ĐÃ đọc diff `xuyen_tam.rs`, `can_dau_mau.rs`, `toc_xuyen_tam.rs`:
  đúng như báo; băm bảng trước = sau). CHƯA đo thời gian dựng bảng sau gom sửa (máy bận).
- G-6 làm sắc mép: lấm tấm còn 23,9 % và 31,7 % trên hai kiểu thử; ảnh xuất không đổi (bài test); CHƯA kiểm qua exe.

## BẢN GIAO: **`target/release/xuong-app-1812h.exe` ĐÃ CÓ (chép 02:32 bằng `cp -n`), CHƯA MỞ, chưa hỏi người dùng**
24.545.280 byte, SHA-256 `ac2eed2763d002ddd84b744d92a717c38c64e2e5de6d6456f23a878a204fdf75` (= tệp đã thử ẩn), PE GUI (subsystem 2). Dựng 01:47
(`_log/dot_1812h/build.log`, rc 0, 0 cảnh báo). KHÔNG ghi đè tệp này; sửa `src/` thêm ⇒ bản sau (1812i…).
TEST LƯỢT CHỐT (PHA 3, `test_7.txt`): xuong-app 566/0/119 (chạy toàn bộ, CPU 100 %), xuong-ve 283/0/3, xuong-toc 74/1/16 (bài thời gian
`dau_cuoi::that_dau_cuoi` 0,336 lúc tải 97–100 %; chạy lại cả tệp một luồng lúc tải 9 %: 2/0/0, 0,226). `toc_dau_mau_app` qua trong lần toàn bộ.
ĐÃ BÁO CHA 02:40 (SendMessage đã tới) + ghi chú chung `…/side-session-notes/local_61d18044-…/toc_1812h_xong_dot.md`.
**I / K / L ĐÃ XONG ~02:55** (mục I, K, L ở dòng 86–113 của `thu_an_1812h.txt`; tôi ĐÃ XEM cả 3 tờ + tờ `_log/dot_1812h/thu_an/
to_sau_18_1812g.png`; ĐÃ GỬI người dùng `to_hai_kieu_cu.png`, `to_sau_18.png`, `to_sau_18_1812g.png`; `to_chieu_cao.png` chưa gửi):
- Hai kiểu cũ: mức nền trong `toc_tep/chan_toc.toml` dòng 74–75 = 0.0 ("chờ kiểm bằng ảnh"). Trắng xoã: +20 đã lộ trán rõ, +30 trán rộng,
  +40 bắt đầu hở dải da mảnh ở thái dương trái. Đuôi ngựa: +20 vừa qua lông mày, +30 rõ, +40 trán rộng, không thủng / không méo. Số đo cần
  để đạt 50 mm: trắng ≈ +30, đuôi ngựa ≈ +46 (trần thanh 40). Đề xuất của tôi: trắng 30, đuôi ngựa 40 (đổi tệp dữ liệu, không dựng lại exe;
  nhưng khi đó hai kiểu cũ ở thanh 0 KHÔNG còn trùng bit 1812g ⇒ phải người dùng quyết + chạy lại test tóc).
- Góc Sau (so được với 1812g): TỐT HƠN: short04 (hết lưới thủng), ponytail01 (hết thủng đỉnh), witchy_lil_bob (mảng thủng → vài đốm).
  CÒN: `mh_culturalibre_hair_18` thủng một mảng da sau đỉnh đầu (1812g hai mảng) ⇒ nợ; `punkduck_alpha7_long2` lưới dây ở đỉnh (như cũ);
  XẤU HƠN: `mh_elvs_50s_updo` gáy răng cưa hở da (1812g liền) ⇒ nghi do nâng theo mắt 15 mm nhấc mép dưới tóc khỏi cổ, CHƯA tra gốc.
- Chiều cao 150 / 175 / 220: tóc ngồi đúng, đi theo co người, không dựng lại bảng.
- **NGƯỜI DÙNG ĐÃ TRẢ LỜI 4 CÂU (2026-12-19 ~10:00, sau khi app khởi động lại và tôi hỏi lại)**: (1) "Mở ngay"; (2) hai kiểu cũ "Theo luật
  50 mm": trắng xoã +30, đuôi ngựa +40; (3) lớp sợi: "Sửa viền rồi mới đưa" (chỉ tóc dài thẳng / bob, cửa sổ lớn); (4) "Xoá cả ba".
  ĐÃ LÀM: (2) sửa tay 2 dòng cuối `toc_tep/chan_toc.toml` = 40.0 / 30.0, chú thích "NGƯỜI DÙNG CHỐT" (bản trước: `giao_dien_sao_luu_2026-12-15/
  toc_hai_kieu_cu/toc_tep/chan_toc.toml`); chạy ẩn 1812h: "chân tóc nền 30 + thanh 0 = 30 mm" / "nền 40 + thanh 0 = 40 mm", 0 lỗi (exe KHÔNG
  dựng lại: tệp dữ liệu đọc lúc mở). ⇒ TIÊU CHUẨN ĐỔI theo lời người dùng: hai kiểu cũ ở thanh 0 không còn giống 1812g (đường đặt vẫn "cũ").
  (1) **1812h ĐANG MỞ cho người dùng: pid 44376, tiêu đề "3Dfactory", mở 10:05; KHÔNG TẮT.** (4) ĐÃ XOÁ `ngoai/makehuman_toc/glb_lop/`,
  `glb_lop2/`, `_tam_h/` (còn `glb_lop3/` 29 tệp; hai tệp `_log/dot_1812h/lon_min/danh_muc_lop.toml`, `danh_muc_lop2.toml` nay trỏ vào chỗ trống).
  XONG ~11:15 (agent `a437711423463110c`): VIỆC A bộ sinh `tests/sinh_chan_toc.rs` (245 dòng, hàm `dong_chot`) giữ nguyên dòng có cụm
  "NGƯỜI DÙNG CHỐT" khi sinh lại; đã chạy bộ sinh: 69 dòng giá trị giống hệt (tôi tự diff), cổng (d) đạt. VIỆC B = mục "PHA 4" + "BỔ SUNG"
  của `test_7.txt`: toc 74/1/16, app 559/7/119, GD-8.1 17/0/0, mọi bài tóc --ignored qua, `than_khac_dang` qua. 8 bài trượt ĐỀU phụ thuộc
  tốc độ máy (CPU ngoài 94–100 %: python / msedge / hola của nơi khác + app người dùng đang mở); không tệp nào trong số đó đọc danh mục tóc /
  `chan_toc.toml` (chỉ `src/ung_dung_chay.rs:127` đọc). Tôi tự chạy riêng ưu tiên High: kiem_gd_5_1 8/0/0, kiem_gd_7_0 5/0/1, tre 5/0/0 QUA;
  `do_may_canh::keo_thanh_ao_va_than_doi_cung_khung` vẫn trượt lúc tải 100 % ("5 dáng", cần > 5: đếm số dáng kịp hiện ⇒ phụ thuộc tốc độ;
  tải 8 % thì qua) ⇒ việc theo dõi cho phiên điều phối (không thuộc tóc). CHƯA có lần chạy TOÀN BỘ 0 trượt sau khi đổi dữ liệu.
  XONG ~11:50 (agent opus `a6a0d6ea40adb73f2`): TRA GỐC (không sửa) lỗi 1 `mh_culturalibre_hair_18` thủng sau đỉnh + lỗi 2 `mh_elvs_50s_updo` gáy
  răng cưa; phân loại K1 hở lưới / K2 chìm dưới da / K3 ảnh trong suốt × giai đoạn 0 đầu mẫu / 1 G-5b / 2 G-9 / 3 G-9 + nền; bảng cả 67 kiểu.
  Tệp mới của nó: `crates/xuong-app/tests/toc_goc_lo.rs`, `ngoai/_cong_cu_toc/goc_lo/`, `_log/dot_1812i/goc_lo/`, báo cáo
  `dot_1812h_toc/goc_lo_sau.txt`. KHI VỀ: tự đọc báo cáo + bản đồ, rồi TRÌNH người dùng các hướng sửa (chọn thuật toán ⇒ phải hỏi).
  ĐÃ HỎI người dùng (ô cuối lượt, CHƯA trả lời): bản sau thử sửa viền tóc theo cách nào: "Giữ độ phủ" (đề xuất) / "Xáo điểm phủ" / (8 điểm phủ).
  KẾT QUẢ TRA GỐC (`dot_1812h_toc/goc_lo_sau.txt` 168 dòng; bảng lớp `_log/dot_1812i/goc_lo/lop.tsv`; bản đồ `…/ban_do/ghep_thu.png`; tôi ĐÃ đọc + so ảnh thật):
  LỖI 1 (thủng sau đỉnh `hair_18`): 100 % là tóc NẰM DƯỚI DA (K2); hở lưới K1 = 0, ảnh trong suốt K3 = 0. Hai gốc chồng nhau: (1) bước chuyển tệp
  G-7 "nhóm cứng" dìm tấm tóc vào đầu mẫu 9–20 mm (trên đầu mẫu: `glb_khop` bản 1 lộ 0 %, `glb_khop_v2` 5,92 %); (2) `day_va_do` chỉ đẩy ĐỈNH ra
  ≥ 1 mm, tam giác to (cạnh 33–45 mm; kiểu khác 60–79 mm) phẳng nên ruột cắt vào sọ cong (võng ≈ L²/8R ≈ 2 mm > khe 1 mm): 19/19 tam giác lộ
  có cả 3 đỉnh TRÊN da. Mức nền và G-9 không gây ra. Cùng bệnh: `elvs_witchy_lil_bob` 1,08 %, `grinsegold_wig_bow_tie` 0,72 % (nửa sau đầu).
  `ho_fit` không bắt vì bắn tia từ da RA + loại vùng "hổng vốn có" khỏi mẫu số. Ảnh thật khớp: mảng da hình đa giác cạnh thẳng.
  LỖI 2 (gáy `updo`), theo agent: mép tóc gáy nhấc 17,5 mm (Δy 15,3 + xuyên tâm 2,6; ĐÚNG độ cao tệp gốc so với mắt, 1812g đặt thấp sai 15 mm);
  ngọn sợi vốn CẮM vào cổ đầu mẫu (43 % đỉnh ngọn dưới da A, hở tv 0,8 mm) nay nổi 5 mm trên cổ B vì hệ số tắt dần dưới sọ chỉ cho 52 %
  (−3,74 thay vì −7,43 mm); `day_va_do` và mức nền dời 0 đỉnh ở gáy; lưới không rách (giãn cạnh max 1,12). Lớp: K3 gáy > 1 %: 24 kiểu.
  TÔI SO ẢNH THẬT THẤY THÊM, agent KHÔNG xét: 1812g mép gáy mờ dần bằng chấm ô cờ, 1812h mép cắt cứng thành răng ⇒ nghi G-6 làm sắc alpha
  (mới ở 1812h; agent áp alpha đã làm sắc cho mọi giai đoạn nên hai giai đoạn ra số giống nhau). CHƯA đo tách ⇒ kết luận lỗi 2 CHƯA đủ.
  Tờ so cho người dùng (đã gửi): `dot_1812h_toc/so_gay_bui_cao_1812g_1812h.png`, `so_thung_bob_tim_1812g_1812h.png` (trái 1812g, phải 1812h).
  Hai nợ cũ `elvs_short_side_do`, `elvs_lara_hair`: nửa sau đầu lộ da 0,00 % ở 1812h (lop.tsv); "ngồi sâu" / "30 % đỉnh cứng" CHƯA tra lại dưới G-9.
  ĐANG CHẠY (giao ~12:20, agent opus mới) TRA GỐC PHẦN VẼ, không sửa mã: (1) thí nghiệm 2×2 cách đặt (exe 1812g / 1812h) × alpha (mềm / sắc)
  bằng mẹo đổi alpha trong GLB thử (a_pre = 0,2875 + 0,125·a ⇒ sau G-6 ra lại a) + danh mục thử qua `XUONG_TOC_TEP`, chạy ẨN; (2) gốc của lưới dây
  đen đỉnh `punkduck_alpha7_long2` và mảng vàng-xanh đỉnh `long01`; (3) quét lớp 67 kiểu. Tệp của nó: `ngoai/_cong_cu_toc/goc_ve/`,
  `_log/dot_1812i/goc_ve/`, báo cáo `dot_1812h_toc/goc_ve_vien.txt`.
  ĐÃ HỎI người dùng (ô cuối lượt ~12:20): sửa thủng sau đầu cách nào: "Nâng mảnh to" (đề xuất: giữ khe cho CẢ MẶT tam giác chứ không chỉ đỉnh;
  ít mã; đúng ý tác giả vì bản gốc để các mảnh này cách da 4–8 mm) / "Chia mảnh nhỏ" (ôm sát 1 mm, nhiều mã hơn, phải nối mép). Câu hỏi viền:
  TẠM RÚT, hỏi lại kèm số khi agent vẽ về (gáy dính cùng chỗ).
  KHI AGENT VẼ VỀ: tự xem các tờ 2×2, rồi hỏi MỘT lượt: gáy (giữ độ cắm ngọn sợi / chỉnh G-6) + viền. Chưa có lời người dùng thì KHÔNG giao agent sửa.
  **NGƯỜI DÙNG CHỌN ~12:40: "Nâng mảnh to"** cho lỗi thủng sau đầu. ĐÃ GHI mục **G-10** vào cuối hợp đồng `dot_1812d/GIAO_DIEN_TOC_TEP.md`
  (bản trước ở `giao_dien_sao_luu_2026-12-15/toc_day_mat/`): hàm lõi mới `xuong_toc::day_mat::day_mat(dinh, tam, da, khe_mat, xet) -> DoMat`:
  mọi điểm mẫu trên MẶT tam giác (cạnh ≥ 8 mm, gần da) cách da ≥ 0,5 mm; thiếu thì nâng cả ba đỉnh theo pháp tuyến da, bù ≤ min(L²/(6·50 mm), 8 mm)
  (không bù chỗ xuyên tai / vai), ≤ 3 lượt. Gọi ở `dat_xuyen_tam` (sau `day_va_do`, vùng bảng xuyên tâm) và app `nang_toc` (sau `nang_va_day`, vùng
  thanh Chân tóc dịch). KHÔNG gọi ở đường "cũ" (hai kiểu zHairezt giữ trùng bit ở thanh 0). Cổng (a)–(e) trong G-10; cổng (c): K2 nửa sau đầu mọi
  kiểu ≤ 0,10 % (trước 3,56 / 1,08 / 0,72), không kiểu nào tăng > 0,05 điểm.
  ĐANG CHẠY (giao ~12:50, agent sonnet mới): viết mã + test + đo G-10. Tệp nó sửa: `crates/xuong-toc/src/{day_mat.rs (mới), lib.rs, xuyen_tam.rs,
  can_dau_mau.rs, nang_chan.rs}`, `crates/xuong-app/src/ghep/{toc_xuyen_tam.rs, toc_vai.rs}`, test mới `crates/xuong-toc/tests/day_mat.rs`,
  `crates/xuong-app/tests/toc_mat.rs`, sửa `tests/toc_goc_lo.rs`; đo ở `_log/dot_1812i/day_mat/`; báo cáo `dot_1812h_toc/day_mat.txt`.
  ⇒ `src/` ĐỔI kể từ đây: bản sau là **1812i** (không ghi đè 1812h). KHI NÓ VỀ: tự đọc diff + báo cáo → review MỘT lượt (agent mới) → test toàn bộ
  → chụp ẩn góc Sau 3 kiểu bệnh + đối chứng bằng bản `--profile thu` → mới hỏi người dùng về dựng 1812i (gom cùng câu hỏi viền / gáy).
  **CẬP NHẬT 12:20 (đồng hồ máy; các mốc giờ ghi trước đó trong ngày có thể lệch ~30 phút)**
  - G-10 LƯỢT 1 VỀ: mã đã cài + dựng được (`day_mat.rs` 137 dòng; `DoXt.mat`; `BangXuyenTam::con_tac_dung`; gọi ở `dat_xuyen_tam` và `nang_toc`);
    cổng (a) đạt; **cổng (b) TRƯỢT**: 24/67 kiểu còn thiếu khe > 0,1 mm sau 3 lượt (tệ nhất 2,48 mm), 40/67 kiểu có tam giác "vượt trần",
    nhiều kiểu nâng chạm trần 8,000 mm; thời gian `day_mat` trung vị 32 ms, max 874 ms (CPU 100 %). (c)(d)(e) CHƯA chạy. Báo cáo `dot_1812h_toc/day_mat.txt`,
    bảng `_log/dot_1812i/day_mat/bang.tsv`. Agent tự thêm (tôi NHẬN): trần TỔNG mỗi đỉnh 8 mm, trần mỗi tam giác trừ phần đã nâng, `THIEU_BO` 1e-5.
  - NGHI VẤN CỦA TÔI (đang đo, chưa chắc): (i) `con_tac_dung` chỉ xét hướng nên trùm vai / cổ (phải dùng trọng số G-9 đầy đủ > 0);
    (ii) mảnh còn thiếu là mảnh xuyên vành tai (không chữa được bằng nâng); (iii) trần 8 mm thấp hơn độ võng thật của mảnh 60–79 mm (~10–12 mm).
    Ý sửa hợp đồng (CHƯA ghi, chờ số): vùng xét = trọng số G-9 > 0; mảnh nào NÂNG THỬ không bớt thiếu thì KHÔNG đụng (thay cho nâng một phần);
    trần chọn theo số đo; thêm nơi gọi thứ ba `ung_dung_toc_song.rs::dich_chan` (đường tóc đung đưa cũng gọi `nang_va_day`); viết lại cổng thời gian
    (cổng "≤ 30 ms gồm day_mat" tôi viết sai: G-9 chỉ đo `bang.ap`).
  - ĐANG CHẠY: (1) agent G-10 (cùng agent lượt 1, đã gọi tiếp) ĐO chẩn đoán, không đổi mã lõi: `tests/toc_mat_chan_doan.rs` (mới), bảng từng tam giác
    `_log/dot_1812i/day_mat/chan_doan.tsv` + `chan_doan_tong.txt` + `ban_do_<id>.png`, cổng (c) trên mã đang cài (`_log/dot_1812i/day_mat/xuat/`),
    thời gian từng bước `thoi_gian.tsv`. (2) agent opus TRA GỐC APP CHẠY ẨN TREO: báo cáo sẽ ở `dot_1812h_toc/thu_an_treo.txt`, nháp `_log/dot_1812i/thu_an_treo/`.
  - **APP CHẠY ẨN TREO** (cả exe 1812g lẫn 1812h): nhật ký dừng sau "[tang] nhận Toc thế hệ 1". Lần ẩn chạy được cuối: 10:04:30; app người dùng mở ~10:05–10:08
    (pid 44376) ⇒ nghi bản đang mở giữ thứ dùng chung. Chưa có gốc. Chặn mọi ảnh ẩn (của ta và phiên khác).
  - TRA GỐC VIỀN VỀ (`dot_1812h_toc/goc_ve_vien.txt`, tôi đã đọc hết + xem ảnh thật `_log/dot_1812i/goc_ve/nhap/that_updo_gm.png` và tờ mô phỏng 2×2):
    gáy răng cưa 1812h ≈ 100 % do G-6 làm sắc alpha (da lộ trong dải mép 23,8 → 49,5 %, phần của cách đặt −0,1); G-6 được: lỗ trong thân tóc 11,5 → 0,18 %.
    Nét đen đỉnh `punkduck_alpha7_long2`: hình + ảnh của tác giả, có từ 1812g, G-6 làm đậm (làm sắc TRƯỚC mipmap). Mảng vàng-xanh `long01`: ảnh tác giả có vùng
    alpha hằng 0,875, G-6 đẩy thành mảng liền. Thí nghiệm bằng MÔ PHỎNG (app ẩn treo), đối chiếu được với ảnh thật búi cao.
  - ĐÃ HỎI người dùng (ô cuối lượt, chưa trả lời): sửa viền theo cách nào: "Vẽ mép hai lượt" (đề xuất) / "Làm sắc nhẹ hơn" / giữ độ phủ khi thu nhỏ / quay về 1812g.
    Chưa có lời người dùng thì KHÔNG giao agent sửa phần vẽ (`crates/xuong-ve/**`, `lam_sac.rs`).
  CÒN: (3) lớp sợi = việc BẢN SAU; đổi cách vẽ viền là chọn thuật toán ⇒ PHẢI trình các cách + số cho người dùng trước khi giao agent.
Việc đã giao trước đó (giao 02:38, agent thử ẩn `aa29233cc7e7bf709`, nay đã xong): (I) ảnh 2 kiểu cũ ở thanh Chân tóc 0 / +20 / +30 / +40 ⇒ `dot_1812h_toc/
to_hai_kieu_cu.png`; (K) góc Sau 18 kiểu ⇒ `to_sau_18.png`; (L) thanh Chiều cao ⇒ `to_chieu_cao.png`; nối mục I, K, L vào `thu_an_1812h.txt`.
KHI VỀ: tự xem 3 tờ → gửi tờ hai kiểu cũ → HỎI MỘT LƯỢT (AskUserQuestion, 4 câu): mở 1812h không; hai kiểu cũ có nâng chân tóc mặc định
không (kèm ảnh); lớp sợi cho bản sau (đề xuất: sửa viền trước rồi mới đưa, chỉ tóc dài thẳng / bob, màn ≥ 1080); cho xoá `ngoai/makehuman_toc/
glb_lop/` + `glb_lop2/` (178 MB mỗi cái) + `_tam_h/` (45 MB) không. Ba kiểu mái chéo (bob01, bob02, punkduck_long2): tôi để nguyên, chỉ báo.

## TEST-7 (`dot_1812h_toc/test_7.txt`, log `_log/dot_1812h/test_7/`; tôi đã đọc)
toc 75/0/16 (lần chạy lại), bang 216/0/1, ve 281/2/3, nhat-ky 11/0/0, chuyen-xuong 5/0/2, app toàn bộ 560/6/119, GD-8.1 17/0/0, mọi bài tóc
`--ignored` của test_6 qua như mốc (mốc: toc 66/0/16, bang 212/0/1, ve 283/0/3, app 549/0/97).
- 1 bài trượt THẬT loại (A): `crates/xuong-app/tests/toc_dau_mau_app.rs:59` đòi kho = `dat_theo_dau_mau` (G-5 cũ); kho nay đi G-9 (không
  `dat_dinh_mat` ⇒ Δy = 0 nhưng vẫn chiếu). ĐÃ SỬA 02:10 bài sang G-9 (agent `a27d6ebb19e6ed9b7`; tôi ĐÃ đọc diff, đúng đề; tệp 77 dòng, vẫn
  LF): kho trùng bit `dat_xuyen_tam(tho, m, 0, bảng)`, bảng dựng đúng 1 lần cho 3 kiểu, `dy_gan_nhat == Some(0.0)`; bài QUA. Bằng chứng (A):
  G-9 so với G-5 lớn nhất / trung vị: long01 11,31 / 0,00 mm, short01 11,85 / 1,65, adrienne 10,35 / 0,91. Chỉ sửa tệp test ⇒ không dựng lại exe.
- 8 bài ngưỡng THỜI GIAN trượt ở lần chạy toàn bộ lúc máy bận (12 tiến trình python `scan2.py` của phiên KHÁC, thư mục nháp `7d529edaad209833`,
  từ 01:15; KHÔNG đụng), chạy riêng 3/3 qua: toc `dau_cuoi::that_dau_cuoi` (0,353 → 0,22 ms, ngưỡng 0,3), ve `kho_anh::tai_4096_duoi_150ms`
  (212 → 45 ms), ve `kiem_xem_4_2::chi_phi_luot_bong…`, app `gd_7_4_mat::tre_keo_num`, `kiem_gd_2_2::lut_gui_20000…`, `kiem_gd_2_2::
  ca_xau_rong_trung…`, `kiem_gd_7_0::ui_khong_cho_tang_200ms`, `tre::keo_thanh_200_khung_tang_gia_3ms`. KHÔNG nới ngưỡng.
- CHƯA có lần chạy TOÀN BỘ xuong-app / xuong-ve nào 0 trượt ⇒ "PHA 3": sau khi thử ẩn + lớp sợi xong, nhắn agent test `a2fe04b7edcf587fa` chạy
  lại toàn bộ xuong-app + xuong-ve một lần (ghi tải CPU); còn trượt vì máy bận thì nói rõ "chưa kiểm lúc máy rảnh".

## ĐANG CHẠY (agent nền; app Claude khởi động lại thì CHẾT, gọi lại bằng SendMessage tới id)
- THỬ ẨN XONG 02:25 (agent `aa29233cc7e7bf709`; `dot_1812h_toc/thu_an_1812h.txt` 82 dòng, tôi ĐÃ đọc; SHA-256 exe
  `ac2eed2763d002ddd84b744d92a717c38c64e2e5de6d6456f23a878a204fdf75`, tôi tự tính lại: khớp). A, C, D, F, G, H ĐẠT; B, E đạt một phần.
  Nhật ký thật: Δy +15,32 mm mọi kiểu danh mục; bảng dựng 1 lần (282 ms lúc CPU 100 %) rồi "dùng lại" 15 lần; đổi "Đầu to" ⇒ dựng lại
  (203–348 ms, Δy 14,30–16,66); 2 kiểu cũ "đường = cũ", nền 0; mức nền 16 kiểu khớp `chan_toc.toml`; làm sắc 0,5–15 ms; bảng Tóc hai mục, thanh
  Chân tóc dùng được ở 1280×800, nhớ mức riêng từng kiểu, hoàn tác / làm lại đúng; xuất GLB / VRM validator 0 lỗi; bộ nhớ đỉnh WS 412 MB /
  private 839 MB. E: alpha ảnh tóc xuất trùng 100 % nguồn; RGB khác ở điểm alpha < 128 (314.628 điểm) NHƯNG 1812g cũng y vậy (0 điểm khác giữa
  hai bản) ⇒ có từ trước, ghi nợ, chưa tra gốc.
  ẢNH (tôi ĐÃ XEM cả 3 tờ `dot_1812h_toc/to_truoc_sau_{1,2,3}.png`; ĐÃ GỬI người dùng 02:35 cùng `lon_min_p4_1080.png`): tốt hơn rõ:
  short04 / ponytail01 / braid01 hết thủng da đỉnh; cortu_straight_bangs, katherine, hair_18, witchy_lil_bob, punkduck_long, curly01 hết che
  mắt; afro01, hair_01, 50s_updo lộ trán. CÒN: bob01, bob02, punkduck_long2 mái chéo che một mắt (thiết kế kiểu; luật 5 vượt trần 40);
  long2 lưới dây đen quanh đỉnh (nợ cũ, bản mới thấy rõ hơn); 50s_updo nhìn bên có mảng răng cưa sau tai, hơi xấu hơn cũ; long01 mảng
  vàng-xanh ở đỉnh (cả hai bản); 2 kiểu cũ y hệt 1812g (đuôi ngựa mái sát lông mày). Không kiểu nào lệch / chìm vào đầu.
  CHƯA kiểm: góc Sau (đã chụp `m_*_S.png`, chưa xem); 49 kiểu còn lại; tóc có theo thanh Chiều cao không (thanh này không đổi hình đầu, không
  dựng lại bảng). Hạn chế kịch bản: lưới 67 ô nằm trong vùng cuộn cao 290 điểm, lệnh `cuon` không tới (phải bấm thanh cuộn).
  Thư mục nháp do agent tạo ở gốc: `_tam_h/` (46 MB) ⇒ xoá phải HỎI.
- Lớp sợi PHA 4 XONG 02:25 (agent C `ab22a8a2a5caaa97c`; mục "PHA 4" của `dot_1812h_toc/lon_min.txt` dòng 163–211; tờ
  `dot_1812h_toc/lon_min_p4_1080.png` tôi ĐÃ XEM (cắt đúng, có mặc đồ), `…_800.png` chưa xem; CHƯA gửi người dùng): trên bản mới, cùng có làm
  sắc: sọc sợi nhìn sau 1080 trung bình 6,70 → 8,01 (long01 3,4 → 7,0), 800 chỉ 7,16 → 7,63; ô cờ viền 2,54 → 3,08, ô cờ trong lòng tóc
  1,19 → 1,81; tối hơn −6 % (long01 −21 %); kiểu 80s mất mảng sáng, đuôi ngựa bị che dây buộc; vạch đen ngôi hết; dựng tóc ×1,6–1,7 (long01
  399 → 646 ms lúc CPU 39 %), bộ nhớ +40–70 MB, đĩa +74,5 MB. Nhận định của agent: chỉ đáng bật ở màn ≥ 1080 cho tóc dài thẳng / bob; 800
  không đáng. Tôi nhìn ảnh: lợi vừa phải, lấm tấm ô cờ thấy rõ (bob cụp nhìn bên). Mức nền trên bộ lớp là xấp xỉ (chép bảng thật).
  Ghi chú: bảng Tóc chỉ hiện ~4 kiểu danh mục mỗi lần và kịch bản không cuộn được (agent phải đổi thứ tự danh mục để bấm).
- Sửa bài test `a27d6ebb19e6ed9b7` (xem trên).

## VIỆC TIẾP
1. Nhận 3 báo cáo; TỰ XEM các tờ ảnh (đầu + cổ + bờ vai, có mặc đồ) trước khi gửi; đọc `thu_an_1812h.txt`.
2. PHA 3 test (xem trên). Nếu sạch (hoặc chỉ còn bài thời gian có bằng chứng tranh CPU): `cp -n` thành `xuong-app-1812h.exe` + SHA-256.
3. Gửi người dùng tờ trước / sau + tờ lớp sợi (kể cả `lon_min_p3_vach.png` chưa gửi), rồi HỎI MỘT LƯỢT: (a) mở bản 1812h không; (b) hai kiểu tóc
   cũ (trắng, đuôi ngựa) có nâng chân tóc mặc định không; (c) 4 kiểu mái rất dài xử lý thế nào; (d) có lấy lớp sợi cho bản sau không, kèm xin phép
   xoá `ngoai/makehuman_toc/glb_lop/` (94 MB) và `glb_lop2/` đã lỗi thời.
4. Báo cha MỘT lần khi xong đợt: G-8 → G-9; cổng "đỉnh bị đẩy" viết lại (loại a ≤ nửa G-5b); THƯỚC lộ da mới `ho_fit` (ngưỡng 1 % / 3 % giữ);
   cổng (a) hai mức + lý do; bài `toc_dau_mau_app` đổi hàm chuẩn G-5 → G-9 (vẫn trùng bit); 4 bài G-8 `#[ignore]` làm hồ sơ; kết quả test; bản 1812h.

## LỌN TÓC (hồ sơ; `dot_1812h_toc/lon_min.txt` mục PHA 2, 3)
Bộ "s5": sợi cách 5 mm, lớp ngoài dời 4 mm, lớp gốc ×0,72; màn 1080 thấy sọc sợi, màn 800 gần như không. 29 kiểu áp / 38 không. Giá trên 1812g:
dựng tóc 552 → 951 ms, +86 MB. Vạch đen đỉnh đầu ĐÃ sửa (nới đảo UV; bộ `ngoai/makehuman_toc/glb_lop3/`, danh mục thử
`_log/dot_1812h/lon_min/danh_muc_lop3.toml`). Viền lấm tấm của lớp dời CHƯA sửa (cần đổi `crates/xuong-ve/src/toc.wgsl` hoặc giảm độ dời) ⇒ bản
sau. `elvs_that_80s_babe_hair` mất vệt sáng. Đã gửi người dùng `lon_min_p2_1080.png`.

## NỢ (không chặn 1812h)
Tách `tests/om_dau_thu.rs` (368 dòng); `dung` đọc GLB + dựng `KcHop` cả thân mỗi lần đổi dáng (350–450 ms, có từ trước); bảng chỉ nhớ 1 mục;
`canh.rs` sát trần 300 dòng; bản sao lưu `g9_muc_nen/…/sinh_chan_toc.rs` chụp SAU khi sửa; thân cực trị cho mức nền (thiếu biến `THAN_THANH`);
tóc dài theo vai / lưng; `elvs_short_side_do` ngồi sâu vào đầu mẫu; `elvs_lara_hair` 30 % đỉnh cứng; tam giác lật khi nâng chân tóc
(`culturalibre_hair_14` 31, `elvs_short_side_do` 25 ở mức nền + 40); nét đen đỉnh `punkduck_alpha7_long2`; bộ nhớ bảng Tóc ~390 → ~830 MB;
4 bài G-8 `#[ignore]` (xoá phải hỏi); exe thử cũ `_log/dot_1812f/cua_so/xuong-app-test1812g.exe` (của phiên cha).

## LUẬT NHỚ
Cargo `--offline --profile thu -p <crate>`, cả máy ≤ 2 cargo (`tasklist | grep -i -c cargo.exe`), cấm clean / --workspace / update / thêm crate;
`--release` chỉ lúc dựng bản giao; mỗi lệnh Bash bắt đầu `cd /d/single-person-v4/xuong &&`; sao lưu `cp -n --parents`; không cửa sổ nhìn thấy
(`XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_NGOAI_MAN_HINH=1`, đổi `USERPROFILE` / `HOME`, giữ `LOCALAPPDATA` / `APPDATA`); ảnh chỉ đầu + cổ + bờ vai, người
lớn, mặc "Bộ công sở"; 2 kiểu cũ (`can_vao_than`) trùng từng bit; không nới ngưỡng / ảnh chuẩn / `kiem/**` / `tests/moc_b0.rs`; không vá theo tên
kiểu; tệp ≤ 300 dòng, hàm ≤ 100; agent chính chỉ quản lý (sonnet mặc định, opus việc khó); không grep cả `crates/`; không ghi đè exe 1612…1812g,
không dựng `xuong-xem.exe`; không tắt tiến trình không do mình mở; dùng `update_plan` + kết lượt bằng `wrap_up`.
