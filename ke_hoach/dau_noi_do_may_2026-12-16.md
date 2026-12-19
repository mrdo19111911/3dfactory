# Đấu đồ may sẵn (`xuong_vai::do_may`) vào app — kế hoạch bước sau (2026-12-16)

Module đã xong và đã so với Python; CHƯA dòng nào của app bị sửa. Số dòng và số ms ghi "ước" là chưa đo.
Làm sau khi agent đang giữ `canh.rs`, `ghep/mau_ao.rs`, `ghep/xuat_ao.rs` nhả tệp.

## A. Mặc bằng đồ may sẵn (ước 35 dòng)
1. `xuong-vai/src/kieu.rs`: `BoDo::anh` thành `Arc<Vec<Anh>>` (sửa theo ở `ghep/vai_glb.rs` và 3 tệp test). Không đổi thì mỗi bước kéo chép lại ảnh: Công sở 9,3 ms.
2. `ghep/vai_that.rs::mac`, nhánh có `than_goc`: đủ cặp `xuong/do_mac/<id>.{glb,gan}` → `DoMay::mo(.., &DocGlbApp, g.da)` một lần (nhớ theo id), rồi
   `DaMac::moi(may.bo_o(&may.dinh_moi(dinh_than, &g.dinh)), nv, dinh_than)` thay cho `mac_tu_tep` + `theo_dang`. Điều kiện thêm: `g.da == nv.da`. Thiếu tệp hoặc thân khác lưới → đường cũ.
3. **Loại mảnh lấy từ tệp.** `DoMay::moi` đã gán `loai` và `da`; đường mới không gọi `mac_nghi`, `phan_loai_manh`, `can_cung`, `can_giay`. Chỗ duy nhất còn gắn cả mảnh vào một xương là `AoNhanh::moi` (`ao_nhanh.rs:64`), chỉ khi `loai == Cung`. Trong tệp, ủng và giày là Ôm nên không dính; Cứng chỉ có 3 mảnh nhỏ của Đồ chiến. Thêm một bài test: mảnh giày Công sở không phải `Cung`.

## B. Áo đổi cùng khung với thân (ước 10 dòng)
Nguyên nhân trễ: `ung_dung_gui.rs::phai_cho` không chờ tầng Vai khi đang mặc đồ, vì cách cũ tính chậm.
1. Trait `KhoVai` (`kieu_ghep.rs`) thêm `fn may(&self, id) -> Option<&DoMay> { None }`. `TangVai::tinh` điền `DuLieuTang::che_da: Option<Arc<CheDa { da_an, de_giay }>>`: hợp các mặt nạ, lấy đế dày nhất; `Some` chỉ khi MỌI món đang mặc là đồ may sẵn.
2. `phai_cho(Vai)` = `do_mac.is_empty() ||` kết quả Vai trong `kho` có `che_da`. `lay_cho_ve` sẵn có sẽ giữ thân tới khi áo về → cùng khung. Lần mặc đầu (đọc tệp, giải ảnh) chưa có `che_da` nên không chặn thân.
3. **Bẫy "Áo đung đưa":** `buoc_ao_song` mở luồng dựng ~3 s mỗi khi bộ đổi `Arc`, tức mỗi bước kéo. Sửa: bộ đổi thì bỏ bản cũ, nhưng chỉ mở luồng khi `!self.lich_su.dang_keo()` (3 dòng).

## C. Ẩn da, móng, đồ lót (ước 30 dòng)
1. `da_an` là mặt nạ cho cả bộ, và app cũng bật/tắt theo bộ: `do_mac` là tập id, `Lenh::MacDo` và `danh_muc` chỉ có 2 id, không có lệnh cởi từng mảnh → đủ dùng. `MacDo` không cởi bộ kia, nên mặc hai bộ cùng lúc được → phải lấy hợp (B1).
2. **Lọc cả lưới móng.** App tách móng khỏi da thành lưới riêng, đánh số đỉnh lại (`PhanMat::rieng[5]`). Đếm trên tệp thật: tay đeo găng kín của Đồ chiến có 560 tam giác móng phải ẩn và 28 đỉnh móng nhô tới 1,1 mm; chỉ lọc lưới da thì móng VẪN nhô. Thêm `PhanMat::an(&self, luoi, da_an)`: `luoi[0].tam = tam_da(&self.tam[0], da_an)`; `luoi[5]` cũng vậy, với `da_an` lấy qua bảng `rieng[5].0`.
3. Gọi trong `canh.rs::cap_nhat`, không gọi sớm hơn: lần mặc đầu, cảnh giữ áo lại chờ ảnh lên card (`cho_vai`); ẩn da trước lúc đó là thủng thân. Cách làm: xử lý Vai trước GanDa; Vai lên cảnh thì nhớ `che_da` của nó; GanDa đưa lên sau khi qua `an`; Vai đổi mặt nạ mà lượt đó không có GanDa (mặc, cởi) thì đưa lại lưới da đang hiện. Giá 0,1–0,5 ms mỗi khung.
4. Đồ lót: giữ `do_lot_che` (0 dòng mới; mặt nạ chỉ tính một lần mỗi tập món).

## D. Đế giày và xuất tệp (ước 20 dòng)
1. Trong app KHÔNG cần nâng người: sàn vẽ ở đáy hộp bao mọi lưới (`canh.rs::dung_lai`), tự hạ theo đế.
2. Khi xuất: `ung_dung_ghep.rs::du_lieu_xuat_kem` dời cả người lên `de_giay` TRƯỚC `phong_deu`. Hàm `nang` đặt cạnh `phong_deu`: cộng y cho `nv.dinh` và cột W của mọi `nghi` (ma trận thế giới); `nghich_gan` nếu có thì nhân thêm phép dời ngược. Nhớ bỏ lối thoát sớm khi `co_nguoi == 1`.
3. Da ẩn: `ghep/xuat_mat.rs::chia` nhận thêm `da_an`, lọc `p.tam[b]` bằng `tam_da` trước khi nối (bảng này dùng số đỉnh thân nên đúng cho cả móng; khoảng `nhom` tự đúng). GLB, VRM, web đều qua đây. Đỉnh giữ nguyên nên hình biểu cảm và trọng số không đổi.

## E. Ghi công (nêu chỗ, CHƯA làm)
`do_mac/NGUON.txt`: cả hai bộ CC-BY-4.0 (Vasian-Digital3D, BRANDON-KRANAWAY), phải ghi công và nói rõ đã chỉnh sửa. Theo mẫu tóc:
- Màn hình: thêm cột ghi công vào bảng `BO` (`vai_that.rs`), tên món thành "tên — ghi công"; thẻ Quần áo (`xuong-bang/src/quan_ao.rs`) hiện phần sau " — " của bộ đang mặc bằng chữ nhỏ, như `chon_toc.rs:203`. Danh sách `chon_do.rs` phải cắt phần sau " — ".
- Tệp xuất: tên vật liệu áo trong `ghep/xuat_ao.rs::vat_lieu`, như `xuat_gop.rs:78` làm với tóc.
- Cùng lúc sửa câu "Mặc áo mất vài giây." ở `quan_ao.rs:58`.

## F. Thừa khi đã đấu xong (chỉ liệt kê, KHÔNG xoá; người dùng quyết)
- 33 tệp, 4.582 dòng của `xuong-vai` kể trong `nghien_cuu/do_theo_than_goc/KET_QUA.md` cùng 54 tệp test. Giữ `chuyen_trong_so`, `trong_so_sach`.
- `vai_that.rs`: `nap`, `mac_tu_tep`, `KcNho`, `con_dung`, `mac_goc`.
- Chưa thừa hẳn: thân khác lưới (nguồn GLB) vẫn cần. Muốn bỏ phải chấp nhận nguồn GLB không mặc được hai bộ này.

## G. Thứ tự và cách kiểm
A → B → C → D, code một lượt rồi test một lượt. Kiểm bằng app thật, cửa sổ ẩn:
- Kéo Chân dài, Eo, Hông khi mặc từng bộ: mọi khung có áo cùng thế hệ với thân; đo lại ms mỗi bước (số hiện có mới là của riêng module).
- Ảnh tay găng Đồ chiến: không còn móng nhô. Mặc, cởi, đổi bộ: không khung nào thủng thân.
- Ngồi và squat khi bật "Áo đung đưa" với Công sở: da dưới áo khoác (mảnh rộng) cũng bị ẩn, áo bay lên có thể lộ lỗ. CHƯA kiểm; nếu lộ thì tính lại mặt nạ trong `xuat.py` không kể mảnh rộng.
- Xuất GLB, VRM rồi đọc lại: đế chạm y = 0, không còn tam giác da ẩn, clip chạy đúng.
