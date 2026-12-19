# Ảnh chuẩn XEM-1.1 (crate cũ `xuong-xem`, bản debug)

- Ngày chụp: 2026-12-10
- Card đồ hoạ: NVIDIA GeForce RTX 4060 Ti (Vulkan)
- Chương trình: `D:\single-person-v4\xuong\target\debug\xuong-xem.exe` (`cargo build -p xuong-xem --offline`)
- Ảnh: BMP 24-bit 640×400, bảng egui ẩn, cửa sổ ẩn, dt cố định 1/60, hoạt ảnh đứng ở t = 0,25 s, chụp đúng khung 10.
- Kiểm: chụp lần hai cùng lệnh vào `xuong/kiem/anh_moi/` rồi `cmp` → cả 4 ảnh giống từng byte (lệch 0,00 %).
  Bản cửa sổ HIỆN (bỏ `XUONG_XEM_AN_CUA_SO`) của `xem_nguoi_ben` cũng giống từng byte.

Chạy từ Git Bash, thư mục `D:\single-person-v4\xuong`:

```
XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_DT=1/60 XUONG_XEM_GIAY=0.25 XUONG_XEM_GOC=truoc XUONG_XEM_CO=640x400 XUONG_XEM_AN_BANG=1 XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP="D:/single-person-v4/xuong/kiem/anh_chuan/xem/xem_gia_truoc.bmp" target/debug/xuong-xem.exe
XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_DT=1/60 XUONG_XEM_GIAY=0.25 XUONG_XEM_GOC=ben XUONG_XEM_CO=640x400 XUONG_XEM_AN_BANG=1 XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP="D:/single-person-v4/xuong/kiem/anh_chuan/xem/xem_gia_ben.bmp" target/debug/xuong-xem.exe
XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_DT=1/60 XUONG_XEM_GIAY=0.25 XUONG_XEM_GOC=truoc XUONG_XEM_CO=640x400 XUONG_XEM_AN_BANG=1 XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP="D:/single-person-v4/xuong/kiem/anh_chuan/xem/xem_nguoi_truoc.bmp" target/debug/xuong-xem.exe 'D:\single-person-v4\xuong\luong\ra\nguoi_khung\nguoi_khung.glb'
XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_DT=1/60 XUONG_XEM_GIAY=0.25 XUONG_XEM_GOC=ben XUONG_XEM_CO=640x400 XUONG_XEM_AN_BANG=1 XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP="D:/single-person-v4/xuong/kiem/anh_chuan/xem/xem_nguoi_ben.bmp" target/debug/xuong-xem.exe 'D:\single-person-v4\xuong\luong\ra\nguoi_khung\nguoi_khung.glb'
```

Ghi chú: `nguoi_khung.glb` là đầu ra của luồng khác; file này đổi thì ảnh `xem_nguoi_*` phải chụp lại.
Bảng biến môi trường: doc đầu `crates/xuong-xem/src/ve/mod.rs`.

## Bộ biến chụp tất định của `xuong-xem` (cập nhật 2026-12-12)

Đã có đủ trong code (`crates/xuong-xem/src/ve/tat_dinh.rs`, bảng ở doc đầu `ve/mod.rs`). Sai cú pháp = cảnh báo stderr rồi bỏ qua biến đó.

| Biến | Ý nghĩa |
|---|---|
| `XUONG_XEM_GOC=truoc\|ben\|sau\|can_mat` | đặt máy quay như nút góc nhìn, ngay khi có lưới (`can_mat`: chính diện, đầu chiếm ~70 % khung) |
| `XUONG_XEM_AN_BANG=1` | không vẽ bảng egui (vùng 3D = cả cửa sổ) |
| `XUONG_XEM_DT=<giây>\|<a>/<b>` | mỗi khung tiến đúng dt cố định (thay đồng hồ thật) |
| `XUONG_XEM_GIAY=<t>` | hoạt ảnh đứng yên tại t giây |
| `XUONG_XEM_CHUP=<file.bmp\|.ppm>` | chụp khung cuối rồi thoát |
| `XUONG_XEM_CO=<W>x<H>` | cỡ vùng vẽ theo điểm ảnh vật lý, khoá đổi cỡ |
| `XUONG_XEM_THOAT_SAU=<giây>\|<n>k` | thoát sau giây (giả lập nếu có DT) hoặc đúng khung n (`10k`) |
| `XUONG_XEM_AN_CUA_SO=1` | cửa sổ ẩn |
| `XUONG_XEM_KHONG_VSYNC=1` | (phụ) tắt vsync để đo tốc độ |

Test: `crates/xuong-xem/tests/chup_tat_dinh_exe.rs` chạy bản debug hai lần với các biến trên → ảnh trùng từng byte, đúng cỡ.
Lưu ý: `target/release/xuong-xem.exe` có ngày 2026-12-10 14:03, TRƯỚC khi bộ biến này được thêm (mã nguồn 14:10); exe release cần dựng lại thì mới có đủ biến. Code không thiếu.
