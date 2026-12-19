# Mặc đồ theo thân gốc: kết quả bản thử (2026-12-16)

## Kết luận: NÊN THAY

Cách mới tốt hơn rõ ở cả hai bộ, cả lúc đứng lẫn lúc ngồi. Lý do chính: cách cũ chỉ nhìn đồ và thân Antonia nên phải đoán mảnh nào nằm ở đâu. Cách mới dùng luôn cái thân mà bộ đồ được may cho, nên không phải đoán.

Đây mới là bản thử Python với 2 bộ đồ. Chưa có dòng Rust nào, chưa chạy trong app.

**Điều kiện đi kèm:** cách mới cần tệp gốc còn thân người mặc. Hai bộ trong app đều có. `CLAUDE.md` ghi 17/26 tệp GLB gốc của `quan_ao` không còn trên máy; những bộ đó không dùng được cách này cho tới khi có lại tệp gốc.

> Cập nhật 23:30: đã xuất thành cặp tệp cho app. Số mới nhất nằm ở mục **Bản xuất** ngay dưới; các bảng phía sau là của bản thử đầu tiên, giữ lại để so.

## Bản xuất (`xuong/do_mac/`)

**Dùng được cho phần B (app đọc).** Hai cặp tệp đúng giao diện trong `ke_hoach/do_da_may_2026-12-16.md`, đã đọc lại từ ổ đĩa và kiểm. Chưa đọc thử bằng `xuong-glb` vì lượt này không được chạy cargo; đã đọc thử bằng Blender 5.3 (đủ mảnh, đủ ảnh, không xương).

| Bộ | `.glb` | `.gan` | Mảnh | Đỉnh | Da ẩn | Đế giày |
|---|---|---|---|---|---|---|
| `bo_cong_so` | 39,60 MB | 5,19 MB | 5 | 20145 | 4783 / 36030 | 23,0 mm |
| `do_chien` | 4,88 MB | 2,37 MB | 12 | 9135 | 7938 / 36030 | 17,9 mm |

Sai số dựng lại từ cặp tệp: thân mặc định 0 mm; thân mập, chân dài, eo–hông lớn nhất 0,004 mm. Tổng mỗi hàng trọng số đúng 65535.

### Số đo: bản thử → bản xuất

"Lún thấy" đo bằng thước của bảng cũ. "Theo tệp" đo bằng đúng mặt nạ da ẩn trong `.gan`; số này cao hơn vì tệp ẩn ít da hơn, để không thủng lỗ.

| Bộ, dáng | Lún | Lún thấy | Theo tệp | Đảo lớp | Giãn p99 |
|---|---|---|---|---|---|
| Công sở, đứng | 5 → 0 | 3 → 0 | 0 | 98 → **108** | 1,74 → 1,73 |
| Công sở, ngồi | 276 → 275 | 107 → 95 | 135 | 140 → **143** | 2,30 → 2,29 |
| Công sở, ngồi xổm | 607 → 578 | 197 → 174 | 236 | 169 → **173** | 2,54 → 2,48 |
| Công sở, thân mập | 5 → 0 | 3 → 0 | 0 | 102 → **117** | 2,05 → **2,07** |
| Công sở, chân dài | 5 → 0 | 3 → 0 | 0 | 97 → **107** | 1,73 → 1,72 |
| Công sở, eo–hông | 5 → 0 | 3 → 0 | 0 | 99 → **110** | 1,72 → 1,71 |
| Đồ chiến, đứng | 0 → 0 | 0 → 0 | 0 | 44 → 41 | 1,64 → 1,64 |
| Đồ chiến, ngồi | 220 → 174 | 68 → 39 | 68 | 266 → 181 | 2,22 → **2,26** |
| Đồ chiến, ngồi xổm | 300 → 229 | 88 → 64 | 99 | 374 → 304 | 2,56 → **2,58** |
| Đồ chiến, thân mập | 0 → **2** | 0 → 0 | 0 | 96 → **101** | 1,94 → **1,96** |
| Đồ chiến, chân dài | 0 → 0 | 0 → 0 | 0 | 44 → 41 | 1,63 → 1,63 |
| Đồ chiến, eo–hông | 0 → 0 | 0 → 0 | 0 | 61 → 60 | 1,64 → 1,64 |

Chữ đậm là chỗ **kém đi**. Đáng kể nhất là đảo lớp của Công sở khi đứng, thêm 10 cặp trên 2514, chủ yếu giữa áo khoác buộc eo và váy. Giữ 4 xương lớn nhất như app gần như không đổi số. Chỗ lún sâu nhất: Công sở ngồi 52 mm, ngồi xổm 59 mm; Đồ chiến 14 và 16 mm.

### Đã đổi gì (đều là luật chung)

- **Cổ áo Công sở:** nguyên nhân là viền cổ gấp vào trong, nằm sâu 25–39 mm trong thân gốc. Đẩy nó ra kéo cả cổ áo ra sau. Nay đỉnh chìm hơn 5 mm trong thân gốc không kéo đồ quanh nó nữa. Khe ở gáy (trung vị) từ 7,4 mm còn 5,0 mm; khi chưa đẩy là 2,3 mm. Ảnh `can_canh_co_ung.png` (trái: tệp xuất, giữa: đẩy kiểu cũ, phải: chưa đẩy).
- **5 đỉnh lún và găng lộ da:** đẩy từ hai phía, cả khi đỉnh da chọc qua giữa một tam giác vải. Công sở hết đỉnh lún. Găng: đầu ngón cái và đầu ngón trỏ hết lòi, nhưng nếu vẽ hết da thì bốn đầu móng tay vẫn nhô nhẹ qua găng (số đỉnh da nhô: 167 → 45). Mặt nạ da ẩn che hết 45 đỉnh này, nên **app phải ẩn da theo `da_an` thì găng mới sạch**. Ảnh `can_canh_gang.png`.
- **Chỗ thân gốc bị cắt bỏ dưới giày** thì không tính trong/ngoài. Thiếu luật này, đai xám trên ủng bị chìm vào ống ủng.
- **Da ẩn:** vải cách da bao xa thì phải ẩn cách mép vải thêm bấy nhiêu. Luật của bản thử để lộ lỗ rộng (trên 7 mm) ở cả hai bộ khi nhìn từ 8 hướng: 154–340 điểm ảnh ở Công sở, 204–2246 ở Đồ chiến. Nay là 0 ở mọi dáng đã đo.
- **Vòng buộc tóc Đồ chiến:** bỏ bằng bảng `bo_mon` trong `nguon.py`.

### Trọng số: lấy lúc đồ đã nằm trên Antonia

Hai cách dưới đây chạy cùng mã, cùng tham số, chỉ khác dáng lúc tìm đỉnh thân gần nhất. Đo trước khi sửa đai ủng, nên giãn lệch 0,01 so với bảng trên. Mỗi ô: lún / lún thấy / đảo lớp / giãn.

| | Trên Antonia (**đã chọn**) | Ở dáng gốc của đồ |
|---|---|---|
| Công sở, ngồi | 275 / 95 / 143 / 2,28 | 324 / 148 / 237 / 2,56 |
| Công sở, ngồi xổm | 578 / 174 / 173 / 2,49 | 622 / 195 / 283 / 2,86 |
| Đồ chiến, ngồi | 174 / 39 / 181 / 2,26 | 218 / 34 / 122 / 2,21 |
| Đồ chiến, ngồi xổm | 229 / 64 / 304 / 2,57 | 266 / 40 / 257 / 2,62 |

Dáng gốc giúp Đồ chiến về đảo lớp nhưng làm Công sở xấu rõ, nên không chọn. Con số "12 và 84" ở bản thử là trọng số trơn lấy thẳng từ thân gốc, không phải dạng B × trọng số thân, nên giao diện tệp không chứa được.

### Loại mảnh khác app ở 4 chỗ

| Mảnh | Tệp | App đang gán | Lý do |
|---|---|---|---|
| Công sở, áo khoác buộc eo | rộng | ôm | hơn 20 % đỉnh cách da trên 3 cm |
| Công sở, váy | ôm | rộng | nằm sát da; app gán theo tên |
| Công sở, ủng | ôm | cứng | sát da |
| Đồ chiến, giày | ôm | cứng | sát da |

Ghi giày là "cứng" thì app bỏ trọng số trong tệp và gán cả chiếc vào một xương; đó là nguồn lỗi giày xuyên cẳng chân trước đây. Hai túi hông Đồ chiến được xếp "cứng" sát ngưỡng: khối lớn nhất chéo 24,0 cm, ngưỡng 25 cm.

### Nhìn thấy gì trong `anh_xuat/` (phải = vẽ từ cặp tệp)

- **Công sở đứng:** cổ áo ôm gáy, găng ở hai tay, băng tay ở bắp tay phải, đai ủng liền. Vạt áo khoác xoè ra sau. Dây đồ lót ren lộ ở vai và lưng.
- **Công sở ngồi:** vạt ca-rô bọc theo mông, hoa văn xoắn ở hông, góc vạt chĩa ra trước. Đùi lộ giữa vạt và ủng.
- **Đồ chiến đứng:** găng phủ kín các ngón (nhờ ẩn da), dây chữ Y thẳng ở giữa lưng, túi và bao súng giữ hình. Ren trắng lộ ở ngực và lưng. Miệng găng có một góc nhọn vểnh lên ở bắp tay.
- **Đồ chiến ngồi:** giày kín ngón chân. Còn khe nhỏ ở đáy quần khi nhìn từ sau.

### Chưa kiểm

- Chưa đọc bằng `xuong-glb`, chưa chạy trong app, chưa bật "Áo đung đưa" với áo khoác loại rộng.
- 49 đỉnh da của Công sở có vải nằm ngay dưới mà vẫn được vẽ, ở viền cổ, mép găng và giữa hai đùi. Ảnh cận cảnh cổ áo không thấy da lòi; hai chỗ kia chưa soi cận.
- Đỉnh cạp áo khoác trước bụng chìm 84 mm trong thân gốc bị kéo ra mặt da; chưa soi cận.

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
2. **Đồ lót ren trắng mặc định lộ ra** ở ngực và lưng Đồ chiến, dây áo lộ ở vai Công sở. Đồ lót luôn được mặc; đây là chuyện chọn đồ lót, không phải lỗi khớp.
3. **Đế giày thấp hơn sàn:** Công sở 23,0 mm, Đồ chiến 17,9 mm. Số này ghi sẵn trong `.gan` (`de_giay`); app cần nâng người lên.

Cổ áo, găng và vòng buộc tóc trong danh sách trước đã sửa, xem mục Bản xuất.

## Nếu thay thì chia việc thế nào

**Làm một lần khi chuẩn bị đồ** (công cụ ngoài app): bước 1–4. Ghi ra tệp gồm vị trí đồ trên Antonia mặc định, ma trận B, trọng số xương và mặt nạ ẩn da. Ma trận B nặng 10,3 MB (Công sở) và 4,7 MB (Đồ chiến) khi chưa nén. Không ghi thân gốc vào tệp.

**App tính khi kéo thanh:** đồ = vị trí gốc + B × độ dời thân, rồi tính lại pháp tuyến. Khi cử động: LBS như hiện nay.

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

Trong thư mục này:
- `python xuat.py`: ghi hai cặp tệp vào `xuong/do_mac/` (dưới 1 phút).
- `python kiem_xuat.py`: đọc lại cặp tệp, kiểm, ghi số và ảnh vào `anh_xuat/` (khoảng 6 phút).
- `python chay.py dung ngoi dang`: bản thử cũ, **ghi đè** ảnh trong `anh/`.
- Mã trước lượt này nằm trong `_sao_luu/`.
