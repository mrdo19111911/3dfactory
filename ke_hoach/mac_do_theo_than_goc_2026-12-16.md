# Mặc đồ theo thân gốc (bản thử, 2026-12-16)

## Gốc lỗi của cách đang dùng
Đường mặc trong `crates/xuong-vai` (~16.000 dòng) chỉ nhận `quan_ao/*.glb`: lưới áo đã MẤT thân người mặc gốc, MẤT xương, MẤT trọng số.
Vì thế nó phải đoán: co theo chiều cao, dời cứng, phân loại mảnh, ICP đoán tư thế, kéo/đẩy TỪNG mảnh về sát da, rồi xếp lại lớp. Mỗi mảnh đi
một kiểu nên lớp chui qua nhau, bề dày mất, mảnh rời; mỗi lỗi sinh thêm một tệp vá.
Riêng bộ công sở còn được tách ở một khung TƯ THẾ DIỄN (hộp bao lệch hai bên), không phải tư thế bind.

## Cái đang có mà chưa dùng (đã đọc phần JSON, 22:15)
- `models/Origin Obj/gloria.glb`: 318 xương, MỌI lưới có JOINTS_0/WEIGHTS_0, POSITION ở tư thế bind, đối xứng, đơn vị cm. Đồ = `MI_{LowerBody,Skirt,Shoes,UpperBody,Gloves}_NPC002`.
  Thân còn: `MI_NPC002` (chân), `MI_NPC002_0` (tay + vai), mặt. Phần da dưới áo và trong ủng có thể đã bị xoá. Bảng tên xương → VRM: `models/_vrm_names/gloria.glb.bones.tsv`.
- `models/quiet_nude_-_kranaway.glb`: không xương, nhưng đủ thân (`Torso.001`, `Arms.001`, `Legs.001`, `Legs`, `Head.001`) cùng hệ toạ độ với đồ. Xét POSITION của lưới
  (chưa nhân ma trận node) thì áo ngực, tất, quần nằm ĐÚNG trên thân; chính ma trận node đặt chúng sang bên cạnh. z âm hướng lên, cm. Cần tự kiểm lại.
- `quan_ao/_phan_loai.json` `/nguon/0` và `/nguon/8`: danh sách vật liệu thuộc mỗi bộ.

## Cách thử (giống CharMorph: đồ gắn vào thân gốc, thân gốc đổi thành thân mới thì đồ đi theo)
1. Lấy đồ + thân gốc ở tư thế bind, đúng hệ trục và đơn vị của Antonia.
2. Đưa về tư thế nghỉ của Antonia bằng xương (gloria: LBS với trọng số gốc, mỗi xương xoay + co theo xương Antonia; quiet: gần chữ T sẵn, căn theo khớp ước từ thân).
3. MỘT trường dời trơn duy nhất thân gốc → Antonia (tương ứng bề mặt thân–thân; chỗ thân gốc thiếu thì dùng lớp trong cùng ôm sát làm thân thay thế).
   Áp CÙNG trường đó cho mọi lớp đồ: thứ tự lớp và bề dày tự giữ, không xử lý từng mảnh.
4. Trọng số: gloria dùng trọng số gốc, đổi tên xương sang xương Antonia, xương phụ (váy, dây) gộp về xương thân cha. quiet lấy từ Antonia qua chính phép tương ứng.
5. Cuối cùng chỉ đẩy nhẹ vài mm chỗ còn chạm da. Da nằm hẳn dưới vải (cách mép > ~1 cm) thì ẩn.
Luật chung cho mọi bộ có tệp gốc; không vá theo tên mảnh hay chỉ số đỉnh (chỉ bảng vật liệu nào thuộc bộ nào là dữ liệu).

## Đánh giá
So cùng góc, cùng tư thế với `kiem/anh_moi/giao_dien_2026-12-15/dot6/ao2/` (đứng + ngồi, trước/bên/sau, hai bộ).
Lỗi phải hết: mảnh trắng bạc sau vai (công sở), vạt đỏ phồng khi ngồi, ngón chân lòi khỏi giày, túi đùi méo, da lòi mông, mép váy nứt.
Số: đỉnh đồ lún trong da, số cặp lớp bị đảo so với tệp gốc, độ giãn cạnh p99 so với tệp gốc (sau khi chia tỉ lệ người).

## Ràng buộc
- Bản thử bằng Python, chỉ thêm tệp mới trong `xuong/nghien_cuu/do_theo_than_goc/`. KHÔNG sửa `crates/**`, `kiem/cong/**`, `quan_ao/`, `models/`, `newcharmorph/`, `bo_xuong`.
- Thân gốc chỉ dùng làm mặt để đo, không chép vào app, không xuất ra tệp giao. KHÔNG chụp ảnh thân gốc; bỏ hẳn lưới `Genitalia.001` và các lưới không thuộc đồ/thân cần đo. Mọi ảnh chỉ là Antonia mặc đủ đồ (có đồ lót mặc định bên dưới).
- Không mở cửa sổ lên màn hình. Ổ D còn 11 GB: tổng tệp sinh ra < 300 MB. Không xoá gì. Không tải gì.
