# Hợp đồng: kết quả công cụ: HỎI rồi mới thay + SINH LẠI XƯƠNG (D50, D51)

Quyết định của người dùng 18/12 (nguyên văn): "1- hỏi thì mới thay vào. 2- phải có chú thích, sẽ mất xương, và phải có cái sinh lại xương." D51 = "Sửa cả ba".
Nguyên nhân gốc và bằng chứng: `khong_da_goc.txt`. Hợp đồng cũ `GIAO_DIEN_KHONG_DA.md` (K-1…K-5) bị thay bằng tệp này.

## T-1 Không tự thay
Công cụ trả về một lưới ⇒ app KHÔNG gọi `doi_nguon`. Tệp kết quả vẫn lưu như cũ; bảng Công cụ hiện thẻ "Kết quả":
- Dòng số liệu: `<tên tệp>: N đỉnh, M tam giác, X xương`.
- CHÚ THÍCH, tính từ phép so kết quả với nhân vật đang có (không ghi cứng theo tên công cụ):
  - luôn có khi kết quả là lưới tĩnh: `Nếu thay: mất thanh dáng người và màu sắc.`
  - kết quả 0 xương mà nhân vật đang có xương: `Kết quả không có xương: không tạo dáng, không chạy động tác, không đội tóc được, trừ khi sinh lại xương.`
  - chỉ liệt kê mục thật sự giảm: `Kết quả không còn: nút biểu cảm (52 → 0), ảnh bề mặt (8 → 0).`
  - `Hoàn tác sẽ trả lại nhân vật cũ.`
- Ô chọn `Sinh lại xương`, kèm dòng nhỏ `chép từ nhân vật trước khi chạy công cụ`: chỉ hiện khi kết quả 0 xương và nhân vật gốc của lượt chạy có xương + bảng gắn da; mặc định BẬT.
- Nút `Thay nhân vật`, nút `Giữ nhân vật` (bỏ thẻ; tệp vẫn còn, dòng trạng thái ghi đường tệp).
Tên AccessKit đúng bằng chữ trên nút / ô. Chạy công cụ khác khi thẻ còn chờ: thẻ cũ nhường chỗ cho kết quả mới (tệp cũ vẫn còn trên đĩa).

## T-2 Thay là hoàn tác được
`Thay nhân vật` ⇒ trước khi thay: tự lưu dự án hiện tại, rồi cất (nguồn cũ, dự án cũ, lịch sử cũ, đường dự án cũ) vào ngăn `nhan_vat_cu` (ngăn xếp).
Hoàn tác khi lịch sử của nhân vật mới đã về đầu ⇒ lấy ngăn ra, trả nguyên nhân vật cũ: thanh, màu, tóc, tách, lịch sử cũ (Hoàn tác / Làm lại của nhân vật cũ dùng tiếp được). Nút Hoàn tác phải sáng trong trường hợp này. Làm lại để thay lần nữa: không bắt buộc (không làm thì ghi rõ trong báo cáo).
Bảng Dáng người khi nguồn là lưới tĩnh: thay "Không có thanh nào." bằng `Nhân vật này là một lưới tĩnh (kết quả công cụ hoặc tệp GLB) nên không có thanh dáng người và màu sắc.`; ngăn còn nhân vật cũ ⇒ thêm nút `Quay lại nhân vật cũ`.

## T-3 Sinh lại xương: mô-đun thuần, crate mới `crates/xuong-chuyen-xuong`, test độc lập
```rust
pub struct BaoCaoChuyen { pub so_dinh: usize, pub lech_p99_mm: f32, pub lech_max_mm: f32, pub so_dinh_xa: usize, pub ms: f32 }
/// Chép khung xương, bảng gắn da và nút gạt (hình biến dạng) của `cu` sang lưới `moi` (cùng hình, khác số đỉnh).
/// `moi` giữ nguyên đỉnh, tam giác, UV, vật liệu của nó.
pub fn sinh_lai_xuong(cu: &NhanVat, moi: &NhanVat) -> Result<(NhanVat, BaoCaoChuyen), LoiChuyen>;
```
(`NhanVat`: `crates/xuong-kieu/src/luoi.rs:22`. Chữ ký có thể chỉnh cho khớp kiểu thật, nhưng phải giữ: vào hai nhân vật, ra nhân vật mới + báo cáo, không đụng đĩa, không toàn cục.)
- Mỗi đỉnh mới: tìm điểm gần nhất trên BỀ MẶT cũ, chỉ xét tam giác có pháp tuyến cùng phía với pháp tuyến đỉnh mới (tích vô hướng > 0), để không bám nhầm qua khe hẹp (kẽ ngón tay, hai đùi, hai môi, nách). Không có ứng viên cùng phía thì lấy điểm gần nhất bất kỳ và đếm vào `so_dinh_xa`.
- Trọng số gắn da: nội suy theo toạ độ trọng tâm, giữ đúng số ảnh hưởng mà `NhanVat` đang dùng, chuẩn hoá tổng = 1. Nút gạt: nội suy độ dời cùng cách.
- Khung xương chép nguyên (tên, cha, ma trận nghỉ). Không đổi đỉnh của `moi`.
- Dùng lại cấu trúc tìm điểm gần nhất sẵn có (ví dụ `crates/xuong-va-cham/src/kc_hop.rs`); chỉ viết mới nếu cái sẵn có không trả được tam giác + toạ độ trọng tâm. Không thêm crate ngoài.
- Tốc độ: cặp thật (khoảng 59 nghìn đỉnh mới, 91 nghìn tam giác cũ) ≤ 1 s ở profile `thu`. Đọc thuật toán và nghĩ cách tối ưu trước khi viết (lưới ô / cây, song song theo cách crate khác trong workspace đang làm).
- Tiêu chí đúng (test):
  (a) lưới giả dựng tay trong test (hộp / trụ có 2–3 xương): `moi` = `cu` ⇒ trọng số trùng (sai ≤ 1e-5); `moi` = `cu` chia nhỏ ⇒ trọng số bằng nội suy;
  (b) hai tấm song song cách 2 mm, pháp tuyến ngược nhau, gắn hai xương khác nhau ⇒ không đỉnh nào bám nhầm tấm kia;
  (c) cặp thật `_log/dot_1812e/khong_da/moi_vao.glb` (54 xương, có da) → `moi_ra.glb` (0 xương): sau khi chép, đặt CÙNG một tư thế cho cả hai (xoay vai, khuỷu, hông, gối, cổ 45–90°), đo khoảng cách từ mỗi đỉnh mới (đã gắn da) tới bề mặt cũ (đã gắn da): p99 ≤ 1 mm, max ≤ 5 mm; đỉnh vùng chân trái có tổng trọng số lên xương chân phải = 0 (và ngược lại);
  (d) `cu` không có bảng gắn da ⇒ lỗi rõ ràng.
- Không đạt ngưỡng (c): KHÔNG nới ngưỡng; báo số đo + vị trí đỉnh tệ nhất (xương gần nhất) để quyết.

**T-3 ĐÃ XONG 18/12 ~18:45** (`chuyen_xuong_xong.txt`): 82–86 ms; nghỉ p99 0,0009 mm, max 0,456 mm; 4 tư thế max ≤ 0,091 mm; 60 đỉnh "xa" quanh mắt trái (công cụ lật chiều mảnh lưới, dự phòng vẫn bám đúng). Không dùng `KcHop` (không trả tam giác), viết lưới ô đều riêng.
**SỬA TIÊU CHÍ (c) phần chân trái / phải** (agent chính, 18/12): tiền đề "= 0" của tôi SAI. Chính nhân vật gốc đã có 5 + 11 đỉnh vùng mông / bẹn mang trọng số chéo chân (0,00003–0,0042). Tiêu chí đúng: "phép chép KHÔNG SINH THÊM trọng số chéo so với nhân vật gốc" (bài `c_cap_that_dat_tu_the_va_chan_trai_phai`, đã qua). Bài `c_chan_trai_phai_tuyet_doi` giữ lại, `#[ignore]`, làm bằng chứng cho lỗi nhỏ có sẵn trong bảng gắn da gốc (việc sau, không thuộc lượt này). Phải nói rõ điều này với người dùng.

## T-4 Dùng trong app
- NHÂN VẬT GỐC để chép = nhân vật đọc từ TỆP VÀO của chính lượt chạy công cụ đó (cùng hệ toạ độ, cùng dáng với kết quả), KHÔNG phải trạng thái hiện tại (người dùng có thể đã chỉnh tiếp sau khi chạy). Đọc ở luồng nền nơi đang đọc tệp kết quả, giữ trong bộ nhớ cùng thẻ kết quả (và trong ngăn `nhan_vat_cu` nếu thay mà không sinh xương); không dựa vào tệp trên đĩa vì lượt chạy sau ghi đè nó.
- Sinh xương thất bại (lỗi của `sinh_lai_xuong`) ⇒ KHÔNG thay, thẻ còn nguyên, dòng trạng thái ghi lý do; người dùng có thể bỏ chọn ô rồi thay.
- Phép chép chạy ở luồng nền (không đứng hình), dù chỉ ~0,1 s.
- `Thay nhân vật` với ô chọn bật ⇒ nguồn mới = `sinh_lai_xuong(nhân vật gốc, lưới kết quả)`. Sau đó Thông tin ghi đúng số xương / nút gạt; tạo dáng, clip đi bộ, đội tóc, xuất GLB / VRM, chạy công cụ lần nữa đều được. `lech_p99_mm > 1` ⇒ dòng trạng thái: `Hình kết quả lệch nhân vật cũ nhiều (p99 … mm): xương có thể bám chưa chuẩn.`
- Ô chọn tắt mà ngăn còn nhân vật cũ ⇒ bảng Dáng người có nút `Sinh lại xương` làm đúng việc trên. Lưới tĩnh mở từ tệp (không có nhân vật cũ) ⇒ nút mờ, chú thích `Không có nhân vật gốc để chép xương.`
- Tầng tóc với nhân vật không xương: dòng trạng thái `Không đội được tóc: nhân vật này không có xương.` (không dùng chữ "da"). Việc tầng Toc lỗi bị tính lại mỗi khung: điều tra riêng bằng nhật ký, KHÔNG vá ở lượt này.

## T-5 Ba lỗi phụ (D51)
1. `cong_cu/luot.rs::chuan_bi`: xuất tệp vào TRƯỚC; công cụ ghi ra tên tạm; chỉ khi lượt chạy thành công mới thay tệp ra cũ. Thất bại ⇒ tệp ra cũ còn nguyên; tệp tạm dở do chính lượt chạy tạo thì được dọn.
2. `ung_dung_ghep.rs::cap_nhat_cay_xuong`: số đỉnh / tam giác / xương / nút gạt ghi mỗi lần nhận kết quả tầng, không phụ thuộc danh sách xương có đổi hay không.
3. Chữ ở bảng Dáng người (T-2).

## T-6 Nhật ký
Mỗi bước trên có dòng `buoc!` (nhóm `cong_cu`, `nguon`; hợp đồng `GIAO_DIEN_NHAT_KY.md`): kết quả chờ quyết (số liệu + những gì mất), người dùng chọn gì, cất / trả nhân vật cũ, báo cáo chép xương (p99, max, ms), tệp tạm đổi tên / dọn.

## T-7 Test
- `xuong-chuyen-xuong`: T-3 (a)–(d).
- `xuong-bang`: thẻ kết quả (chữ, ô chọn, nút, tên AccessKit), chữ lưới tĩnh.
- `xuong-app`: (1) công cụ giả trả lưới ⇒ KHÔNG thay; thanh, màu, tóc, lịch sử còn nguyên; (2) `Giữ nhân vật` ⇒ như cũ, tệp còn; (3) `Thay nhân vật` + sinh xương ⇒ xương > 0, đội tóc không lỗi, đi bộ được, Thông tin đúng số; Hoàn tác ⇒ nhân vật cũ với đúng giá trị thanh đã chỉnh; (4) thay không sinh xương ⇒ chú thích lưới tĩnh, bấm `Sinh lại xương` xong có xương; (5) công cụ thất bại lần hai ⇒ tệp ra cũ còn nguyên; (6) Thông tin khác 0 với lưới không xương.
- Thử ẩn trên exe: chạy `hullyeah · don` thật qua các bước (1)–(4). ẢNH: chỉ chụp khi nhân vật trong khung nhìn đang mặc "Bộ công sở" và CHƯA bị thay; sau khi bấm `Thay nhân vật` thì KHÔNG chụp ảnh nào, kiểm bằng nhật ký từng bước + dòng trạng thái + tệp xuất.

## T-8 Tầng đang lỗi bị gửi lại mỗi khung (817 dòng lỗi trong 5 phút)
Nhật ký mới cho thấy lý do gửi: "gửi lại vì đang lỗi [Toc]" (`nhat_ky_app.rs:95`, `ung_dung_gui.rs:43`). Tìm NGUYÊN NHÂN GỐC trước (đoạn mã nào quyết định gửi lại, vì sao thiết kế vậy, có ca nào cần thử lại thật không), ghi bằng chứng vào báo cáo, RỒI mới sửa: một tầng lỗi vì đầu vào (lỗi tất định) chỉ được tính lại khi đầu vào của nó đổi (lệnh mới, nguồn mới, tệp mới), không phải mỗi khung. Nếu việc thử lại là cố ý cho một ca cụ thể thì giới hạn đúng ca đó và nêu rõ. Test: tầng giả lỗi 300 khung liên tiếp không lệnh nào ⇒ thợ chỉ nhận 1 lần gửi; có lệnh mới ⇒ gửi lại 1 lần. Cổng GD-8.1 không đổi.

## Ngoài lượt này (ghi lại, làm sau)
Tự dựng xương từ đầu cho tệp lạ không có nhân vật gốc (plugin `bonedry` / `humancreator.sinh_xuong`); gắn lại ảnh bề mặt và màu cho lưới kết quả; chuyển thanh dáng người sang lưới kết quả (kết quả công cụ là một bước của dự án).
