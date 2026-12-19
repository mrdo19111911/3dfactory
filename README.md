# xuong — một app, nhiều máy 3D, theo hướng plugin

`xuong` gom các máy dòng lệnh (Sculta, Hullyeah, BoneDry, Jolteon, humancreator = NewCharMorph…) thành một lệnh.
Mỗi máy là một **plugin**; thêm máy mới = thêm một thư mục `plugins/<tên>/plugin.toml`, không phải viết Rust.

```
cargo build --release                      # ra target/release/xuong.exe (~1 MB)
xuong plugin                               # liệt kê plugin và lệnh
xuong lenh sculta.eval                     # cổng vào/ra, tham số của một lệnh
xuong chay jolteon.render --vao mesh=a.glb --ra anh=a.png
xuong luong luong/ghe.toml --xem           # chạy cả dây chuyền, đưa kết quả lên trang xem sống
xuong luong luong/nguoi.toml --bien "thanh=Breast big=1;Waist narrow=1" --xem
xuong luong luong/ghe.toml --cua-so        # chạy xong thì mở kết quả trong cửa sổ riêng (xuong-xem)
xuong xem a.glb                            # đưa một file GLB lên http://localhost:8010/xem_song.html
```

## Cấu trúc

| Thư mục | Việc |
|---|---|
| `crates/xuong-loi` | kiểu dữ liệu, trait `Plugin`, `KhoPlugin`, kiểu `Luong`, plugin giả `gia` |
| `crates/xuong-tien-trinh` | biến `plugin.toml` thành plugin chạy chương trình ngoài |
| `crates/xuong-luong` | đọc, kiểm, chạy luồng theo thứ tự phụ thuộc; nhớ bước không đổi |
| `crates/xuong-cli` | lệnh `xuong` |
| `crates/xuong-xem` | cửa sổ xem 3D `xuong-xem` (xem mục cuối) |
| `plugins/` | khai báo từng plugin — cách viết: `plugins/README.md` |
| `luong/` | luồng mẫu (`ghe.toml`, `nguoi.toml`); kết quả ở `luong/ra/<tên>/` |

Luồng là file TOML gồm các bước `plugin.lenh`; bước sau lấy file ra của bước trước bằng `${id.cong}`
(ví dụ và cú pháp: `crates/xuong-loi/src/luong.rs`). Bước nào đầu vào và tham số không đổi thì không chạy lại.

`--cua-so` (dùng riêng hoặc cùng `--xem`) mở mục `xem` cuối của luồng bằng `xuong-xem.exe <tep.glb>` — chương trình
này phải nằm cùng thư mục với `xuong.exe`; `xuong` không chờ cửa sổ đóng, và cửa sổ tự nạp lại khi file đổi.
Chưa có `xuong-xem.exe` thì luồng vẫn xong, chỉ in lời nhắc build: `cargo build --release -p xuong-xem`.

Các máy họ Sculta được tìm ở `C:/Users/Ryzen/src/<tên>/target/release/` (đổi bằng biến môi trường `XUONG_SRC`).
Thư mục plugin: `--plugins` hoặc `XUONG_PLUGINS`; trang xem: `--viewer` hoặc `XUONG_VIEWER`.

## Cửa sổ xem `xuong-xem`

Cửa sổ Rust (winit + wgpu + egui + gltf) mở một file GLB có xương, hoạt ảnh và nút gạt. Da được gắn bằng CPU nên
**không giới hạn số xương mỗi đỉnh** (trang web Babylon chỉ 8, three.js chỉ 4).

```
cargo build --release -p xuong-xem         # ra target/release/xuong-xem.exe (cạnh xuong.exe)
xuong-xem luong/ra/nguoi_khung/nguoi_khung.glb
xuong-xem                                  # không có file: hiện nhân vật giả
xuong luong luong/nguoi_khung.toml --cua-so   # chạy luồng rồi mở mục xem cuối trong cửa sổ
cargo test -p xuong-xem
```

- File được theo dõi theo (giờ sửa, cỡ): có bản mới là tự nạp lại, giữ lựa chọn trên bảng theo tên. File hỏng hoặc
  đang ghi dở thì giữ nhân vật cũ và báo "LỖI ĐỌC" trên bảng.
- Chuột (trong vùng 3D, ngoài bảng): kéo trái = xoay quanh vật; kéo phải hoặc giữa = dời; cuộn = phóng to/nhỏ.
- Bảng bên trái (kéo được rộng 220–520):
  - **Thông tin**: số đỉnh, tam giác, xương, nút gạt, hoạt ảnh, số xương mỗi đỉnh nhiều nhất, thời gian gắn da (ms).
  - **Góc nhìn**: Trước / Bên / Sau / Vừa khung; ô "Khung dây", "Hiện xương".
  - **Chuyển động**: chọn hoạt ảnh hoặc "(nghỉ)", Phát/Dừng, Về đầu, thanh thời gian, tốc độ 0–2×.
  - **Nút gạt**: lọc theo tên; mỗi hàng có ô "tự tay" + thanh 0..1 (bỏ dấu = theo hoạt ảnh); nút "Trả hết về hoạt ảnh".
  - **Xương**: cây cha–con (lọc tên, mở hết, gập hết); bấm một xương để xoay thêm bằng tay quanh x/y/z (−180..180°),
    "Về 0", "Về 0 tất cả".
- Biến môi trường:
  - `XUONG_XEM_THOAT_SAU=<giây>`: tự đóng sau ngần ấy giây.
  - `XUONG_XEM_CHUP=<file .bmp/.ppm>`: chụp ảnh ngay trước khi thoát; không đặt THOAT_SAU thì chụp ở khung 60 rồi chạy tiếp.
  - `XUONG_XEM_KHONG_VSYNC=1`: tắt vsync để đo tốc độ.
  - `XUONG_PHONG=<file .ttf>`, `XUONG_PHONG_DEU_NET=<file .ttf>`: phông chữ. egui không kèm phông, nên mặc định đọc
    Segoe UI / Tahoma / Arial của máy; không có phông nào thì chữ trên bảng trống.
- Giới hạn đã biết: chưa ai thử chuột và bảng bằng tay thật; chưa vẽ UV và ảnh da (GLB của luồng chưa có); với
  `--cua-so`, `xuong-xem.exe` phải nằm cùng thư mục với `xuong.exe`.
