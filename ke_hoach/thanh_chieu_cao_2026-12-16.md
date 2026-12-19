# Thanh "Chiều cao": phóng đều cả người

Người dùng duyệt ngày 16/12 ("Thêm thanh"). Làm SAU bản dựng có bố cục mới, vì chạm `xuong-app`, `xuong-bang`, `xuong-ve`.

## Ý chính
Phóng đều cả người theo một hệ số `k` (1,0 = như hiện nay). Thân, xương, áo, tóc vẫn tính ở cỡ gốc. Hệ số chỉ vào ở hai chỗ cuối: lúc xem và lúc xuất. Nhờ vậy kéo thanh KHÔNG phải tính lại áo hay tóc.

## Interface
| Chỗ | Thêm gì |
|---|---|
| `xuong-app/src/kieu.rs`, `DuAn` | `co_nguoi: f32`, `#[serde(default = …)]` = 1,0. Tệp dự án cũ mở lên vẫn như cũ. |
| `xuong-bang/src/kieu.rs`, `Lenh` | `DatCoNguoi { cu: f32, moi: f32 }`, đảo được, gộp bước khi kéo như các thanh khác. Giá trị NaN, vô cực hoặc ngoài khoảng bị từ chối. |
| `xuong-bang`, dữ liệu xem | `co_nguoi` và `cao_goc_m` (chiều cao lưới nghỉ ở k = 1). |
| `xuong-app/src/ghep/xuat.rs` | `phong_deu(&mut NhanVat, &mut [ChuyenDong], k)`, gọi ĐÚNG một chỗ trước khi ghi tệp. |

## Giao diện
- Đứng đầu mục "Thanh chính" (thành 11 thanh). Không tính vào tổng 709.
- Hiện bằng cm: `k × cao_goc_m × 100`. Khoảng kéo tương ứng khoảng 150–190 cm, chỉ dáng người lớn.
- Có chấm cam khi k ≠ 1; "Đặt lại mục này" và "Đặt lại tất cả" đưa về 1; "Chỉ hiện thanh đã chỉnh" và ô tìm thấy được nó.

## Khi xem
Phóng người lên k lần trông y hệt đặt máy quay và sàn nhỏ đi k lần. Vậy chỉ đổi ở một chỗ khi đưa máy quay sang bộ vẽ (vị trí, tâm, gần/xa chia k), cộng với cỡ ô lưới sàn chia k. Không sửa từng shader. Chọn xương và tay nắm xoay dùng cùng máy quay đã đổi nên vẫn khớp.
- Kéo thanh không được tự đưa khung về "Vừa khung", nếu không sẽ không thấy người cao lên.
- Bấm "Vừa khung" thì vẫn vừa người ở cỡ mới.

## Khi xuất (GLB, VRM)
Nhân k vào: vị trí đỉnh, độ dời của hình (morph), độ dời nghỉ của xương, độ dời trong clip, lưới áo và tóc. Với VRM còn có bán kính va chạm và độ dời tâm của xương lò xo. KHÔNG nhân vào góc xoay, pháp tuyến, trọng số, UV. Ma trận nghịch tính lại từ xương đã phóng.

## Tiêu chí xong
1. k = 1: tệp xuất giống từng byte với trước khi sửa; ảnh xem giống từng điểm.
2. k = 1,1: chiều cao lưới đọc lại từ tệp xuất = 1,1 × gốc, sai ≤ 1e-5 m; vị trí xương và đỉnh ở giữa clip đi bộ cũng = 1,1 × gốc, sai ≤ 1e-4 m.
3. Kéo thanh khi đang mặc áo: không tầng nào từ Than tới Vai phải tính lại (kiểm bằng bộ đếm tầng).
4. Một lần kéo = một bước hoàn tác. Lưu rồi mở lại giữ đúng k. Tệp cũ không có trường này mở được.
5. Ảnh ẩn k = 0,92 / 1 / 1,1 cùng máy quay: chân vẫn chạm sàn, bóng đúng chỗ.

## Ràng buộc
- Theo `bao_cao/luat_agent_2026-12-16.md`. Sao lưu vào `bao_cao/giao_dien_sao_luu_2026-12-15/chieu_cao/`.
- KHÔNG chạy `cargo test -p xuong-vrm` (đã bị từ chối). Kiểm VRM bằng cách đọc lại tệp xuất từ test của `xuong-app`.
- Vật lý tóc/áo đung đưa tính ở cỡ gốc: chấp nhận, không chỉnh trọng lực.
