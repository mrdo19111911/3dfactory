# Mặc đồ theo thân gốc: kết quả bản thử (2026-12-16)

## Kết luận: NÊN THAY

Cách mới tốt hơn rõ ở cả hai bộ, cả lúc đứng lẫn lúc ngồi. Lý do chính: cách cũ chỉ nhìn đồ và thân Antonia nên phải đoán mảnh nào nằm ở đâu. Cách mới dùng luôn cái thân mà bộ đồ được may cho, nên không phải đoán.

Đây mới là bản thử Python với 2 bộ đồ. Chưa có dòng Rust nào, chưa chạy trong app.

**Điều kiện đi kèm:** cách mới cần tệp gốc còn thân người mặc. Hai bộ trong app đều có. `CLAUDE.md` ghi 17/26 tệp GLB gốc của `quan_ao` không còn trên máy; những bộ đó không dùng được cách này cho tới khi có lại tệp gốc.

## Cách làm (một luật chung cho mọi bộ)

1. **Khớp xương:** đưa thân gốc cùng đồ về dáng nghỉ của Antonia. Tệp có xương (gloria) thì dùng xương; tệp không có xương dùng được (quiet) thì khớp mặt thân với mặt thân.
2. **Trường dời:** một trường trơn đưa mặt thân gốc trùng da Antonia, áp y hệt cho đồ. Các lớp đồ dời cùng nhau nên không bị đảo lớp.
3. **Đẩy nhẹ:** đồ còn chìm trong da thì đẩy ra bằng một trường trơn, khe 3 mm.
4. **Gắn kết:** mỗi đỉnh đồ gắn với 64 đỉnh thân (ma trận thưa B). Trọng số xương của đồ = B × trọng số thân. Kéo thanh trượt: đồ dời B × độ dời của thân.

Không có luật riêng theo tên mảnh. Dữ liệu riêng từng bộ chỉ gồm: tệp, đổi trục, vật liệu nào là đồ và vật liệu nào là thân, bảng tên xương.

## Bảng số (cũ → mới, đo lại ở lượt chạy cuối)

- **Lún**: số đỉnh đồ chìm trong da quá 1 mm. **Lún thấy được**: phần lún mà da ở đó không bị đồ che (da bị che thì app ẩn đi).
- **Đảo lớp**: số cặp lớp đồ có thứ tự trong/ngoài ngược với tệp gốc.
- **Giãn p99**: 1% cạnh giãn nhiều nhất giãn gấp mấy lần so với tệp gốc.

| Bộ, dáng | Lún | Lún thấy được | Đảo lớp | Giãn p99 |
|---|---|---|---|---|
| Công sở, đứng | 0 → 5 | 0 → 3 | 404 → 98 / 2514 | 2,73 → 1,74 |
| Công sở, ngồi | 569 → 276 | 261 → 107 | 500 → 140 | 3,57 → 2,30 |
| Công sở, ngồi xổm | 1456 → 607 | 730 → 197 | 524 → 169 | 3,87 → 2,54 |
| Công sở, thân mập | 0 → 5 | 0 → 3 | 417 → 102 | 2,99 → 2,05 |
| Công sở, chân dài | 0 → 5 | 0 → 3 | 397 → 97 | 2,72 → 1,73 |
| Công sở, eo–hông | 0 → 5 | 0 → 3 | 405 → 99 | 2,73 → 1,72 |
| Đồ chiến, đứng | 4 → 0 | 2 → 0 | 2224 → 44 / 4988 | 4,02 → 1,64 |
| Đồ chiến, ngồi | 380 → 220 | 140 → 68 | 1989 → 266 | 5,14 → 2,22 |
| Đồ chiến, ngồi xổm | 483 → 300 | 189 → 88 | 1879 → 374 | 5,52 → 2,56 |
| Đồ chiến, thân mập | 0 → 0 | 0 → 0 | 2409 → 96 | 4,26 → 1,94 |
| Đồ chiến, chân dài | 0 → 0 | 0 → 0 | 2231 → 44 | 4,01 → 1,63 |
| Đồ chiến, eo–hông | 0 → 0 | 0 → 0 | 2236 → 61 | 4,02 → 1,64 |

Chỗ cách mới **kém hơn**: Công sở lúc đứng có 5 đỉnh lún (sâu nhất 5,5 mm), cách cũ có 0.

Thời gian:

| Việc | Cũ (app Rust, release) | Mới (Python + numba) |
|---|---|---|
| Mặc Công sở | 2,62 s | 5,0 s, làm một lần khi chuẩn bị đồ |
| Mặc Đồ chiến | 4,42 s | 11,7 s và 33,1 s (hai lượt), làm một lần khi chuẩn bị đồ |
| Kéo thanh, Công sở | 0,67 s | 5,0 ms |
| Kéo thanh, Đồ chiến | 0,55 s | 2,5 ms |

Hai cột **không so thẳng được**. Số cũ lấy từ `ke_hoach/bao_cao/ao_mau_xong.txt` và là thời gian cả app phản hồi. Số mới chỉ là phép nhân B × độ dời. Bước khớp mặt của Đồ chiến dao động từ 8,0 s tới 28,8 s giữa hai lượt; tôi đoán do máy đang bận việc khác, chưa kiểm.

## Lỗi trong bản giao việc

| Lỗi | Sau khi thay | Nhìn thấy gì |
|---|---|---|
| Mảnh trắng bạc sau vai | Hết | Đó là băng tay; nay nằm quanh bắp tay phải |
| Vạt đỏ phồng khi ngồi | Đỡ, **chưa hết** | Hai bên cân hơn, nhưng vạt vẫn bọc theo mông và góc vạt chĩa ra trước |
| Ngón chân lòi khỏi giày | Hết ở các ảnh đã xem | Giày ôm bàn chân, ống ủng không loe |
| Túi đùi méo | Hết | Bao súng và túi hông giữ hình hộp |
| Da lòi mông | Hết ở phần mông | Còn một khe nhỏ ở đáy quần Đồ chiến khi ngồi và ngồi xổm, nhìn từ sau (cách cũ cũng có) |
| Mép váy nứt | Hết | Khe còn thấy ở ống quần trước là đường xẻ cạnh khoá kéo, có sẵn trong tệp gốc |

Ngoài danh sách: găng đen của Công sở trước dồn ở eo, nay nằm trên hai bàn tay; cổ áo tròn và cân; áo ngực đen che đúng ngực; dây đai lưng thẳng, chữ Y ở giữa.

## Chỗ còn xấu

1. **Vạt áo khoác ca-rô khi ngồi và ngồi xổm:** hoa văn xoắn ở cạnh hông, góc vạt chĩa ra trước. Đây là giới hạn của cách gắn vải theo xương. Muốn vạt rủ xuống phải mô phỏng vải.
2. **Cổ áo Công sở ngả ra sau**, hở khỏi gáy khi nhìn bên. Trong tệp gốc cổ áo đứng thẳng.
3. **Găng dài Đồ chiến:** lộ chút da ở đầu ngón cái, một đầu ngón khác và một đốm ở cổ tay.
4. **Đồ lót ren trắng mặc định lộ ra** ở ngực và lưng Đồ chiến, dây áo lộ ở vai Công sở. Đồ lót luôn được mặc; đây là chuyện chọn đồ lót, không phải lỗi khớp.
5. **Vòng buộc tóc của Đồ chiến lơ lửng sau đầu trọc**, vì nó đi kèm mái tóc không có trong bộ.
6. **Đế giày thấp hơn sàn:** Công sở 18,7 mm, Đồ chiến 15,7 mm. App cần nâng người lên bằng bề dày đế.

## Nếu thay thì chia việc thế nào

**Làm một lần khi chuẩn bị đồ** (công cụ ngoài app): bước 1–4. Ghi ra tệp gồm vị trí đồ trên Antonia mặc định, ma trận B, trọng số xương và mặt nạ ẩn da. Ma trận B nặng 10,3 MB (Công sở) và 4,7 MB (Đồ chiến) khi chưa nén. Không ghi thân gốc vào tệp.

**App tính khi kéo thanh:** đồ = vị trí gốc + B × độ dời thân, rồi tính lại pháp tuyến. Khi cử động: LBS như hiện nay.

**Nên thử thêm khi làm thật:** với Đồ chiến, lấy trọng số lúc đồ còn ở dáng gốc cho kết quả ngồi tốt hơn (lún thấy được 12 thay vì 68, đảo lớp 84 thay vì 266). Với Công sở, trọng số lấy từ xương gốc lại kém hơn (157 so với 107; 397 so với 140). Hai phép thử không cùng một cách làm nên chưa rút được luật chung.

## Tệp trong `xuong-vai` sẽ không còn cần

Chỉ liệt kê, **chưa xoá gì**. Tính bằng cách dò `use` trong mã nguồn (không tính test): 33 tệp, 4.582 dòng, chỉ `mac_nghi` và `theo_dang` dùng tới:

`bam_mat_than, be_day, can_cung, can_giay, dat_manh_lech, day_ao, do_hinh, do_xuyen, han_trung, kiem_dau_vao, lech_cung, lop_hinh, mac_nghi, mau_mat, nap_bit, no_ong, no_ong_lat, no_ong_quat, phan_loai_manh, theo_dang, thoat_khe, thu_tu_lop, tia_ao, vua_dang, vua_dang_canh, vua_dang_chon, vua_dang_chon_tt, vua_dang_cu, vua_dang_so, vua_dang_thoi, vua_dang_tron, vua_dang_tt, vua_dang_tu_the`

Lưu ý trước khi bỏ:
- `phan_loai_manh`: phần "Áo đung đưa" (`ao_nhanh`) đọc loại mảnh (ôm / rộng / cứng). Phải ghi loại mảnh vào tệp chuẩn bị rồi mới bỏ được.
- `chuyen_trong_so` và `trong_so_sach` phải giữ, vì `xuong-app/src/ghep/toc_vai.rs` còn dùng.
- 54 tệp test gọi tới các tệp trên (51 ở `xuong-vai`, 3 ở `xuong-app`), phải bỏ hoặc viết lại.
- Bộ nào mất tệp gốc thì vẫn cần đường cũ.

## Chưa kiểm

- Chưa chạy trong app Rust, chưa thử xuất GLB/VRM.
- Chưa dùng đúng clip ngồi của app. Ảnh `ngoi` dùng thân ngồi thật lấy từ dữ liệu app đã xuất; ảnh `ngoi_tay_buong` là dáng tôi tự dựng cho giống ảnh chụp app.
- Mới thử 2 bộ. Chưa thử váy dài, áo rộng, giày cao gót.
- Thân khác chỉ thử ba kiểu: mập, chân dài, eo–hông. Chưa thử kéo nhiều thanh cùng lúc.
- Phần da ẩn tính một lần ở dáng đứng, chung một luật cho cả cũ và mới; app hiện chưa ẩn da theo luật này.

## Chạy lại

`python chay.py dung ngoi dang` trong thư mục này (khoảng 2 phút). Ảnh và số nằm trong `anh\`, mỗi loại có ba góc: `_1truoc`, `_2ben`, `_3sau`.
