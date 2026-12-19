# Handoff: app Rust `xuong` (viết lại toàn bộ 2026-12-16 ~12:10)

Bản dài trước đó (nhật ký 12–16/12): `xuong\ke_hoach\bao_cao\giao_dien_sao_luu_2026-12-15\handoff_xuong.truoc_2026-12-16.md`.
KHÔNG đụng `d-single-person-v4.md`, `…-newcharmorph.md`, `…-xuong-mat.md`, `…-xuong-xuat-kiem.md`.

## Mục tiêu
Chuyển phần tính toán nhân vật từ Python (`bo_xuong`, `newcharmorph`) sang MỘT app Rust ở `D:\single-person-v4\xuong`; Python giữ làm đáp án. Người dùng: "chạy rả rích qua đêm, đến sáng mai hoàn thiện cho tôi". Phiên `99bd2a88-…` (16/12) được bảo "Làm tiếp ở đây" → THAY phiên điều phối cũ (`a1cd2ef1-…`, bị ngắt 09:15).

## Bốn phản hồi mới nhất của người dùng (sáng 16/12) = việc đang làm
1. "Chờ bản cuối": KHÔNG mở app bản 06:28.
2. "app có vẻ nặng. Bạn đã sử dụng đa luồng chưa? đã có đoạn tăng tốc GPU cho nhanh chưa?" → phải trả lời thẳng kèm số đo.
3. "bố trí quá rối rắm… xổ tung ra mấy trăm cái đặc trưng" + `/design` "thiết kế lại giao diện cho tôi".
4. Xem bản vẽ xong: "dáng người, cũng chia thành các mục con, rồi mới đi tiếp sang bên phải" → ĐÃ vẽ và đăng, đã nhắn agent Bố cục; app chưa xong.

## Bản thiết kế: XONG, đã đăng lại
- https://claude.ai/artifact/M2Vsenrw7EaC6mCfXtGamm (slug `a22c4f8e-f139-4e8b-852e-869d9238fa10`). Link cũ `MMQVi3ge…` không mở được ở tài khoản này.
- Nguồn trên đĩa: `xuong\ke_hoach\thiet_ke_giao_dien_2026-12-16\` (`Main.dc.html`, `canvas.json`).
- Bố cục: thanh trên; 6 bước bên trái; dưới "Dáng người" bung 7 mục con, bảng bên phải CHỈ hiện thanh của mục đang chọn; ô tìm và "Chỉ hiện thanh đã chỉnh" áp dụng mọi mục; dải góc nhìn trên vùng 3D; thanh phát dưới.
- Mục con (tôi đếm thử): Thanh chính 10, Đầu và mặt 499 (9 phần nhỏ), Thân trên 70 (4), Eo và hông 53 (3), Tay 29 (3), Chân 33 (3), Khác 25 (2); tổng 709. Số chốt lấy theo app, lệch thì sửa bản vẽ.
- Version đã đăng `1797400608-f29a` (12:56: số phần nhỏ và tên thanh theo app, thêm Chiều cao, thanh 0 = gốc / 100 = mức thường / kéo quá đầu tới 200). Đã chạy thử bằng Chrome ẩn. Người dùng có sửa tay trên trang → luôn đọc lại bản đang sống trước khi đăng. Lần này giữ bo góc 5px, đổi khung cố định 1440×953 thành rộng 100% để chân trang không bị đẩy ra ngoài.

## Đang chạy (còn 1 agent nền: App nặng; của phiên 16/12; app Claude khởi động lại là bị ngắt, phải gọi lại)
Luật chung: `xuong\ke_hoach\bao_cao\luat_agent_2026-12-16.md`. Sao lưu: `ke_hoach\bao_cao\giao_dien_sao_luu_2026-12-15\{nang,bo_cuc,…}\`.
- **App nặng** (`a0739701e5a955cb3`): XONG ~14:00 → `kiem\anh_moi\giao_dien_2026-12-15\nang\KET_QUA.md`. Mặc váy 2,25→1,37 s, công sở 6,47→4,13, chiến 13,10→8,83; kéo thanh khi mặc áo 3,73→1,63 / 12,24→4,58 / 37,57→9,01 s. GLB 3 bộ trùng từng byte. `xuong-app/src`, `xuong-ve/src` đang là bản SAU; exe `target\release\xuong-app.exe` 13:44 CHƯA test lại. Còn: đi bộ chưa rõ có chậm hơn không (khung > 25 ms: 2/8 → 4/8 lần); RAM công sở/chiến +29–40 MB; test `kiem_gd_2_3` trượt vì thân nhanh lên, `kiem_gd_xuat_nut` trượt (nghi do bảng); đề xuất `kc_hop.rs` bỏ khối xa (`nang\_thu\kc_hop_de_xuat.rs`).
- **Bố cục lượt 1**: XONG ~12:21 (đã kiểm: 131/0/1, ảnh `…\dot6\bo_cuc\`). Số phần nhỏ thật: Mắt và mày 122, Mũi 52, Môi và miệng 76, Má 34, Cằm và hàm 48, Trán và sọ 79, Tai 41, Gáy và cổ 24, Kiểu mặt chung 23 (bản vẽ đã sửa theo).
- **Bố cục lượt 2**: XONG 12:52, đã kiểm log + ảnh → NHẬN (bảng 139/0/1; ảnh `…\dot6\bo_cuc_v2\`). Giữ "Chọn đồ" dạng đóng sẵn ở thẻ Xương (mặc được từng món, việc thẻ Quần áo không làm được). Còn nhỏ: ô lọc và dấu "–" ở cây xương hơi mờ. `xuong-bang/**` rảnh nhưng CHỜ App nặng đo xong mới cho sửa (kẻo lệch số đo trước/sau).
- Sau khi agent App nặng xong: thêm nút Hoàn tác (Ctrl+Z đã chạy, chỉ thiếu lệnh trong `LenhXem` + nút; chạm cả `xuong-bang` lẫn `xuong-app`).
- **Kéo thanh vượt mức thường**: người dùng yêu cầu 16/12 ("bị hạn chế trong khoảng 0-100, là không ổn"). Bản giao việc: `xuong\ke_hoach\mo_rong_muc_keo_2026-12-16.md` (tối đa 2 lần; thanh tuổi và `Head big` giữ mức cũ). Làm CÙNG đợt nút Hoàn tác. Bản vẽ đã sửa xong.
- **Thanh "Chiều cao"**: người dùng ĐÃ DUYỆT 16/12 ("Thêm thanh"). Bản giao việc: `xuong\ke_hoach\thanh_chieu_cao_2026-12-16.md`. Làm sau bản dựng có bố cục mới (chạm `xuong-app`, `xuong-bang`, `xuong-ve`); opus.
- Agent bố cục bị hệ thống chặn khi sửa `kich_ban_buoc.rs` (cho `keo` tự tìm thanh trong phần đóng): KHÔNG làm thay; kịch bản dùng `go <tên>` trước `keo`.
- **Giày công sở**: XONG ~12:30, đã kiểm log + ảnh → GIỮ bản `no_ong.rs` 09:10 (207 dòng). Đứng: hết xuyên, ống kín mặt sau. Debug 148/0/63 (bỏ qua thêm 1 = bài chẩn đoán mới). Cổng vải đầy đủ 21/4: VAI-2.6/3.5/3.6 trượt sẵn, VAI-2.7 trượt lúc máy bận, chạy riêng 6/6 đạt → chạy lại ở lượt kiểm cuối. Còn lại: squat xuyên 45,8 mm, ngồi 50,9 mm trong app (giày bám cứng cẳng chân); vệt da mảnh ở đế; đế giày có lớp tách nhẹ ở mặt trước. `xuong-vai/**` đang rảnh.

- **13:50 người dùng nhắn "làm tiếp đi, xong thì mở bản mới cho tôi"** → ĐƯỢC PHÉP mở cửa sổ app thật khi bản mới qua kiểm (chỉ bản mới, một lần). Bản mới: `target/release/xuong-app-1612.exe`.
- **Kéo vượt mức + Hoàn tác**: đã giao agent sonnet 13:50 (giữ `xuong-bang/**`, và `xuong-app/src` sau khi App nặng có `KET_QUA.md`); nó tự test 3 crate, dựng release, chụp ẩn vào `…\dot6\vuot_muc\`, sao lưu `vuot_muc\`. Sau đó: một agent kiểm độc lập (xem ảnh + cổng xem/gd/vải + `xuong-kiem --tang nhanh`) → mở app → đợt Chiều cao.

- **14:10 bỏ khối xa trong `xuong-va-cham/src/kc_hop.rs`**: giao agent sonnet (`a9c931b5fe91418c3`), phải trùng từng bit; kết quả ở `ke_hoach\bao_cao\kc_hop_xong.txt` (DAT/KHONG_DAT); agent kéo vượt mức (`a87d92836f64b8819`) chờ tệp này rồi mới dựng release. Agent đó cũng điều tra `kiem_gd_2_3` (không sửa test; đổi cách chấm phải hỏi người dùng).
- Câu trả lời đa luồng/GPU: ĐÃ nói với người dùng 14:10 kèm số ở `nang\KET_QUA.md`.

- **14:30 bỏ khối xa `kc_hop.rs`: XONG, NHẬN** (trùng từng bit 12.008 điểm; test ở `src/kc_hop_thu.rs`). `kiem_gd_2_3` KHÔNG phải lỗi app: chạy `--release` qua (thân 107 ms, mặt 48, tóc 51), chỉ trượt ở bản debug vì mỗi khung giao diện debug quá chậm. Cổng `kiem/cong/gd.toml:97` quy định chạy debug nên GD-2.3 SẼ ĐỎ ở cổng; không tự đổi cổng/test. Lượt kiểm cuối chạy thêm bản `--release` để có bằng chứng, rồi HỎI người dùng có cho mục này chạy `--release` không.

- **14:56 BẢN 1612 CHỐT**: `target/release/xuong-app-1612.exe` (14:55; bố cục v2 + app nặng + kc_hop + kéo vượt mức + Hoàn tác). Test: bảng 145/0/1, app 302/0/15, ve 266/0/3 (log `_thu\`). Ảnh `…\dot6\vuot_muc\du_an\`. Đã biết: Đồ chiến ở Eo+Hông 200% bị loại 1 mảnh tất (có báo trên app); Ngực to 200% có mảng lật ở bụng trái; "Chân dài" hiện 143% khi ở 200% (giao sửa cùng Chiều cao).
- **Người dùng than "sao lâu thế? Bạn không dùng subagent song song à" (14:55)** → chạy song song tối đa; một lệnh cargo = 2 dòng `cargo.exe` (đã sửa luật agent).
- **Đang chạy song song từ 14:57**: kiểm độc lập (`a7c484917bf23a449`, ghi `…\dot6\kiem_doc_lap\kiem_nhanh.txt` = MO_DUOC/CHUA_NEN → MO_DUOC thì MỞ APP cho người dùng ngay); cổng vải/xem/gd + lượt nhanh (`a49d7098e477d0c76`, log `bao_cao\cong_1612\`); Chiều cao (`ad7ea6134170cf1bd`, opus, dựng ra `xuong-app-1612b.exe`, KHÔNG đè bản 1612).

- **15:10 ĐÃ MỞ `xuong-app-1612.exe` cho người dùng** (PID 36480; kiểm nhanh = MO_DUOC). Không tắt, không ghi đè. Yêu cầu "mở bản mới" đã xong; bản sau thì báo rồi mới mở.
- **Áo rời người khi Chân dài 100%** (lỗi có sẵn, cả 3 bộ; ảnh `…\kiem_doc_lap\_luoi_c.png`): giao opus 15:10, giữ `xuong-vai/**` + `xuong-app/src/ghep/vai_that.rs`, sao lưu `ao_theo_chan\`, exe thử `xuong-app-ao-chan.exe`; kèm câu hỏi vì sao áo hiện trắng xám.

- **15:30 người dùng chê tóc đơn sơ, mắt không màu, không lông mi** → giao song song 2 agent opus theo `xuong\ke_hoach\mat_mi_toc_2026-12-16.md`: MẮT (mắt, lông mi, lông mày, bảng màu; exe `xuong-app-mat.exe`, ảnh `…\dot6\mat_mi\`) và TÓC (ảnh sợi cho 2 kiểu cũ, màu tóc, ≥4 kiểu sinh bằng code; exe `xuong-app-toc.exe`, ảnh `…\dot6\toc_dep\`). Thứ tự nhả tệp chung: `bao_cao\chieu_cao_xong.txt` → `ngoai_hinh_xong.txt`. Danh sách tóc tải thêm: `bao_cao\toc_nguon_de_xuat_2026-12-16.md`, PHẢI HỎI người dùng trước khi tải.
- Cùng tin đó người dùng xin thêm màu quầng vú và lông vùng kín: tôi KHÔNG làm (đã nói với người dùng); không giao agent nào.

- **Người dùng nói rõ: app này là bản CLONE CharMorph.** Đối chiếu 16/12, CharMorph có mà app chưa có: tạo ngẫu nhiên, màu da, tư thế mẫu, đồ lót sẵn (bra/panties của Antonia), tự đưa đồ/tóc của mình vào, nhập/xuất tệp thông số, kiểu hoạt hình (toonify). Đã hỏi người dùng có làm tiếp không; chờ trả lời.

- **Người dùng chốt: mặc định TẮT chế độ người lớn** → giao agent sonnet làm đồ lót mặc sẵn (nguồn bra/panties của Antonia; exe `xuong-app-lot.exe`, ảnh `…\dot6\do_lot\`, sao lưu `do_lot\`; nối tệp chung sau `ngoai_hinh_xong.txt`). Người dùng cũng muốn có nút BẬT chế độ đó: tôi đã từ chối, không làm.

- **Người dùng: "phải có đủ các bộ phận như người… khía cạnh giải phẫu"** → giao thêm cho agent MẮT: răng, lợi, lưỡi, móng, môi, màu da đều. Màu quầng vú, chi tiết bộ phận sinh dục, lông vùng kín: vẫn từ chối (đã nói với người dùng).

- **Người dùng yêu cầu thanh gạt đậm nhạt cho màu**: 0 = màu như hiện nay, 0,5 = chuẩn người thường (mặc định), 1 = đậm nhất. Đã ghi vào cuối `mat_mi_toc_2026-12-16.md`, giao agent MẮT (trường + hàm chung) và TÓC.

- **15:40 kiểm độc lập bản 1612: XONG, không lỗi chặn** (`…\dot6\kiem_doc_lap\`). Mặc áo lúc máy bận: Váy 0,81 s, Công sở 2,49, Đồ chiến 6,76. Lỗi còn: A/B thanh gộp Chân dài (agent Chiều cao đang sửa); C Đồ chiến mất quần dài ở Eo+Hông 200% (đã giao agent áo); D cột bước bị che ở 1100×700 và E số đếm thanh đã chỉnh (giao agent sonnet, sao lưu `cot_buoc\`). Chưa kiểm sâu GLB. Váy xanh tay rời thân: có sẵn, chờ người dùng quyết.

- **15:42 người dùng: "cái váy hỏng rồi, xoá cái váy bị rách kia đi"** → gỡ `vay_xanh_mu` khỏi `BO` trong `ghep/vai_that.rs` (giao agent ÁO `af4e12d9546cf672e`, gồm test + dự án cũ có váy vẫn mở được). App còn Đồ chiến, Bộ công sở. KHÔNG xoá GLB nguồn trong `quan_ao/`, KHÔNG đổi cổng `vai.toml`/test `ba_bo`. Việc "tư thế tay áo váy xanh" trong danh sách chờ quyết: BỎ. Bản 1612 đang mở vẫn còn váy; hết ở bản sau.

- **16:00 agent ÁO `af4e12d9546cf672e` BỊ BỘ LỌC AN TOÀN NGẮT** (`[general_harms]`, req_011Ci58ZHdNyDs66SPXPiveH). Không gọi lại, không làm thay, không giao agent khác; chờ người dùng quyết (phiên mới hoặc đổi model). Tôi chỉ đọc diff: sạch, không có gì lạ.
  - Mã đã nằm trong cây: `xuong-vai/src/theo_dang.rs` (mới) + `ghep/vai_that.rs` (mặc một lần ở dáng gốc rồi dời áo theo thân; `BO` còn Đồ chiến, Bộ công sở). Bản gốc ở sao lưu `ao_theo_chan\`.
  - CHƯA test, CHƯA dựng exe có bản gỡ váy (`xuong-app-ao-chan.exe` 15:23 có sửa áo nhưng còn váy). Ảnh `dot6\ao_theo_chan\`: hai bộ bám người ở Chân dài ±100%, Tay dài 100%.
  - (Sửa lại 16:12) chỗ bỏ so trọng số da VRM trong `tests/co_nguoi.rs` là của agent CHIỀU CAO, test mới do chính nó viết hôm nay: VRM ép còn 4 xương/đỉnh nên trọng số lệch ≤ 0,0077; vị trí vẫn đo chặt (1,2e-5 m). Không phải nới test có sẵn.
  - Exe 15:59 (`xuong-app-1612b.exe`, log `_thu\ao_theo_chan\dung_app2.log`) là bản TRỘN DỞ, không giao.
  - Cần soi: dự án cũ có váy mở ra người trần, log kịch bản không báo gì (test `mo_du_an_cu_co_vay_da_bo` đòi có 1 dòng báo, chưa chạy).

- **16:11 CHIỀU CAO: XONG, NHẬN** (`chieu_cao_xong.txt` DAT; ảnh `dot6\chieu_cao\`; GLB/VRM ở k=1 trùng từng byte 4 ca; k=1,1 đúng). Chưa chạy lại cả 3 crate sau khi agent khác sửa → để lượt test ghép. Tôi quyết nâng đầu trên 190 → 220 cm và sửa núm che số: giao agent CỘT BƯỚC `a425f2e513cc699c0` (nay giữ `xuong-bang/src`). `ngoai_hinh_xong.txt` đã có (16:00).

- **Người dùng chọn "Mở phiên mới" cho phần ÁO** → phiên `phan-ao` (`local_e5c21a38-fcdd-46e1-9bb0-667ae3ae5ac3`), dùng chung thư mục, giữ `xuong-vai/**` + `ghep/vai_that.rs` + test áo; xong thì ghi `ke_hoach\bao_cao\ao_xong.txt`. Phiên này không đụng các tệp đó; chờ báo rồi mới ghép.

- **16:37 chạy cổng: XONG, phải chạy LẠI sau khi ghép** (log `bao_cao\cong_1612\`; chạy lúc agent khác đang sửa mã nên lẫn lỗi biên dịch dở). Xem 32/32. Vải 21/25 (VAI-2.6/3.5/3.6 cũ, 2.7 do máy bận). GD 26/27, GD-2.3 nay ĐẠT → không cần hỏi đổi sang `--release` nữa. DA-2.10/4.2/5.2: trượt CŨ, người dùng đã chấp nhận TỒN. GD-1.0/1.1: lỗi biên dịch do mã đang sửa. GD-8.1 lệch ảnh chuẩn 9,24%: do giao diện đổi bố cục (tôi suy ra, chưa soi ảnh) → khi có bản ghép, cho người dùng xem ảnh mới rồi xin duyệt, KHÔNG tự thay ảnh chuẩn. Lượt nhanh chạm trần 900 s, 8 miền chưa chạy → chạy lại khi máy rảnh.

- **CỘT BƯỚC: mã XONG, test bảng đạt hết (`_thu\cot_buoc_bang4.log`), CHƯA chụp ảnh** (máy kín cargo). Cả cột bước cuộn được; đếm theo hàng nhìn thấy; Chiều cao 150–220 cm; cột số rộng thêm cho " cm". Hoàn tác sau mặc áo → tóc → đi bộ: bỏ lần lượt clip, tóc, áo. Khi có bản ghép PHẢI chụp: 1100×700 mở hết mục, 1440×900 mục Thông tin, Chiều cao 150/196/220. Còn sót: chú thích `xuong-app/src/lenh.rs:29` ghi 150–190. `xuong-bang/src` rảnh, trừ phần MẮT/TÓC/ĐỒ LÓT nối.

- **17:25 BA PHIÊN cùng sửa cây mã** (người dùng: "Bạn cần thống nhất với nó"). Bảng chia tệp: `ke_hoach\bao_cao\chia_tep_2026-12-16.md`. Phiên "Charmorph tính năng và zero trust" (`local_411a3859-604b-45ec-9b65-37c77a5fea84`) làm gói màu ngực + lông vùng kín theo lời người dùng Ở PHIÊN ĐÓ (mặc định tắt); phiên này KHÔNG làm, không sửa, không gỡ phần đó. Đã nhắn phiên đó, phan-ao và 3 agent; Phiên đó ĐÃ ĐỒNG Ý (17:30), không đổi gì; agent hình học của họ còn chạy, đoạn họ giữ ghi trong bảng. Ghép khi đủ: MẮT, TÓC, ĐỒ LÓT xong + `ao_xong.txt` + `charmorph_goi_xong.txt` → test chung → exe chung → ghi `ghep_xong.txt`. KHÔNG khôi phục tệp chung từ sao lưu. Đề xuất checklist của phiên đó: `bao_cao\de_xuat_checklist_charmorph_2026-12-16.md`, chờ người dùng duyệt mới ghi CHECKLIST.md.

- **17:45 DỰNG NHANH**: thêm `[profile.thu]` (release, `lto = false`) vào `Cargo.toml` (sao lưu `…\dung_nhanh\Cargo.toml`). Mỗi agent mất >90/120 phút chờ biên dịch vì `lto = true`. Đo: 3 tệp test xuong-app 14 s so với >8 phút. Mọi bên thử bằng `--profile thu`; bản giao và cổng vẫn `--release`. `target/thu` 1,2 GB, ổ D còn 17 GB (99 % đầy).

- **17:48 ĐỒ LÓT: XONG, NHẬN** (test do_lot 2, lenh 4 đạt, `_thu\do_lot\test13.log`; 21 ảnh `…\dot6\do_lot\` đã xem). Cạnh vải giãn 2,93 lần ở Ngực to 200% (da giãn 3,45). Gom sửa lúc ghép: màu đồ lót khi xuất GLB/VRM chưa theo màu chọn (`ghep/xuat_gop.rs`, màu vải cố định); test/ảnh chuẩn dùng `DuAn::default()` sẽ có thêm 1 lưới Vai đầu; GLB nguồn ở `xuong\do_lot\`.
- **17:50 giao agent CỘT BƯỚC 2** (sonnet): thanh về 0% vẫn chấm "đã chỉnh", chú thích lenh.rs:29, ảnh 1100×700 / 1440×900 / Chiều cao 150-196-220 vào `…\dot6\cot_buoc\`, exe `xuong-app-cot.exe`.
- Quần áo 2 bộ vẫn hiện trắng xám trong ảnh mới: chờ câu trả lời của phan-ao.

- **17:50** `xuat_gop.rs`, `xuat.rs`, `ung_dung_ghep.rs` giao TÓC (7 kiểu tóc đã chốt hình, 20 test tóc qua theo báo của agent); TÓC làm luôn màu đồ lót khi xuất.

- **17:55 CỘT BƯỚC 2: XONG, NHẬN** (dấu "đã chỉnh" so theo số đang hiện, `thanh_keo::khac_hien`; test `xuong-bang` đạt hết `_thu\cot_xuong_bang.log`; ảnh `…\dot6\cot_buoc\` đã xem).
- 17:55 gửi người dùng ảnh xem trước mặt `…\dot6\xem_truoc_mat.png` (MẮT chưa báo xong). Để ý khi gom sửa: viền đỏ đậm ở mép bóng quanh hốc mắt/mũi (có cả ở mức 0, do chất da cũ).

- **18:03 PHIÊN CHARMORPH: XONG** (`charmorph_goi_xong.txt`), ngừng sửa app/bang/ve tới khi có `ghep_xong.txt`; mặc định tắt, trùng 0 điểm ảnh (theo báo của phiên đó, chưa kiểm lại ở đây). vl_toc lệch 4,297 % giao TÓC. GD-8.1 không do da.wgsl.

- **18:08 QUẦN ÁO (phan-ao): XONG, NHẬN** (`ao_xong.txt`: áo lệch ≤1,2 mm, kéo thanh 0,6–0,7 s thay vì 2,9–5,0 s; VAI-2.6/3.5/3.6 trượt cũ). Trọn xuong-app 17:45: 311 đạt/6 trượt, đã chia: ngoai_hinh ×2 → MẮT; mau_toc ảnh nhỏ + vl_toc 4,297 % → TÓC; kiem_gd_4_1 (khoá do_lot) → ĐỒ LÓT 2; gd_8_1 ×2 (9,24 %) → người dùng duyệt ảnh.
- **18:15 giao tiếp**: phan-ao tô màu vải thật (xong ghi `ao_mau_xong.txt`, exe `xuong-app-ao-mau.exe`, ảnh `dot6\ao_mau\`); agent ĐỒ LÓT 2 (sonnet) sửa vệt lòi sau hông (exe `xuong-app-lot2.exe`, ảnh `dot6\do_lot2\`). Sau TÓC: nối màu vải vào `xuat_gop.rs`.

## Bước tiếp
1. Đọc báo cáo 2 agent còn lại; lỗi ghép giữa `xuong-app` và `xuong-bang` giao sửa một lượt.
2. Một lượt test + cổng xem/gd; dựng release `xuong-app` (không ghi đè `xuong-xem.exe`); chụp ẩn 3 bộ áo và các thẻ vào `…\dot6\`; một agent kiểm độc lập có xem ảnh.
3. `xuong-kiem --tang nhanh` (gần nhất 330/333, đỏ DA-2.10/4.2/5.2 đã bỏ) → `timeout 400 bash ke_hoach/cong_cu/dong_bo.sh` (checklist 324 xong / 0 trượt / 18 bỏ).
4. Báo người dùng: câu trả lời đa luồng/GPU kèm số, link bản vẽ, hỏi có mở bản mới không.

## Hiện trạng đã biết
- App tự tắt: ĐÃ SỬA (Vulkan mất thiết bị → Windows dùng DX12). Bản 06:28 = `target/release/xuong-app-0628.exe`.
- Áo: Đồ chiến xem được 3 mặt; Công sở mặt sau chưa ổn (hở lưng, mép váy rách); Váy xanh chưa ổn cả 3 mặt. Mặc ~26 s / ~13 s.
- Giới hạn đã báo: file xuất để áo/tóc dáng nghỉ, tóc cứng theo đầu; mở GLB ngoài không chỉnh dáng; "Áo đung đưa" mặc định tắt.

## Chờ người dùng quyết (KHÔNG tự làm)
- Đặt lại tư thế tay áo váy xanh (2–3 ngày, rủi ro cao); thêm "áo lệch thân" thành tiêu chuẩn cổng vải; ghi công tóc/quần áo vào meta VRM; phép `cargo test -p xuong-vrm` (XUAT-3.9 tạm gỡ); duyệt 17 preset biểu cảm VRM; chụp lại 3 ảnh chuẩn `di_bo_0_5s_*`; gỡ ignore 4 test DONG; bỏ trùng MAT-10.1 (`mat_de_xuat_bo_trung.md`); nhóm F–J trong `BO_DUOC_TONG_2026-12-14.md`; các danh sách xoá (`DE_XUAT_XOA_TONG.md`…).
- MotionBricks: "Để sau" → không tải/cài.

## Ràng buộc cứng
- Hỏi trước khi xoá; chỉ xoá khi người dùng nói rõ nhóm nào. "accepted" không phải phép xoá/ghi đè đáp án/đổi cách chấm. Phép không chuyển qua phiên khác (`cargo test -p xuong-vrm` từng bị từ chối: không thử lại, không vòng). Không ai tự duyệt ảnh. "Giữ nguyên tới cuối dự án": mọi `*.truoc_*`, `*.bak`, `_cu_*`, nháp, `phat_hanh\ra\`, `target-phat-hanh`, crate `xuong-xem` cũ.
- KHÔNG mở cửa sổ nhìn thấy được, không giành tiêu điểm/chuột/phím; chỉ `XUONG_XEM_AN_CUA_SO=1` / `XUONG_XEM_NGOAI_MAN_HINH=1`. Mở app thật chỉ khi người dùng muốn.
- "code đơn giản thắng code phức tạp. Không code thắng code đơn giản." Sửa code theo luật chung, không vá theo tên bộ/đỉnh. File ≤ 300 dòng, hàm ≤ 100. Cargo `--offline -p <crate>`, tối đa 2 lệnh cùng lúc, không `clean`, không `--workspace`.
- Không đổi ngưỡng/cách chấm (uỷ quyền "bạn quyết cho tôi" chỉ cho tiêu chuẩn Da). VAI-3.5/3.6 chỉ chấm `vay_xanh_mu`, `do_chien`, `bo_cong_so`.
- Không xử lý model học sinh/vị thành niên, `huyen*`, `japanese_school_uniform*`, Marie Rose; chỉ Antonia, dáng người lớn. Tải từ mạng: nguồn chính thức, checksum, `xuong/ngoai/<ten>/` + `NGUON.md`; cấm MB-Lab, file Epic.
- Không tắt tiến trình không do mình mở; không đụng `viewer/`, `.claude/`, `_cho_xoa/`, file nguồn chỉ đọc.
- Agent chính chỉ quản lý; sonnet mặc định, opus việc khó. Code một lượt → test một lượt → review một lượt.
