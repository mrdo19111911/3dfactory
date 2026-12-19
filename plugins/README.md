# Viết một plugin cho `xuong`

Mỗi plugin là một thư mục `plugins/<tên>/` có file `plugin.toml`. Không phải viết Rust: plugin chỉ khai
"chương trình nào, gọi với đối số gì". Chương trình có thể là file .exe, Python, hay bất cứ gì chạy được từ dòng lệnh.

```toml
ten = "sculta"                         # a-z, 0-9, _ ; duy nhất
mo_ta = "dựng, đo và cắt gọt hình khối bằng lệnh"
chuong_trinh = "${env:XUONG_SRC|C:/Users/Ryzen/src}/sculta/target/release/sculta.exe"
qua_gio_giay = 120                     # mặc định 120; quá thì giết tiến trình, báo lỗi
thu_muc_chay = "${lam_viec}"           # mặc định: thư mục nháp của lần chạy

[moi_truong]                           # biến môi trường thêm cho tiến trình (tuỳ chọn)
PYTHONIOENCODING = "utf-8"

[[lenh]]
ten = "eval"
mo_ta = "chạy mã Sculta, xuất lưới"
doi_so = ["eval", ["--in", "${vao.mesh}"], "--out", "${ra.mesh}", "${tep:code}"]
vao = [{ ten = "mesh", loai = "glb", tuy_chon = true }]
ra  = [{ ten = "mesh", loai = "glb" }]
van_ban_ra = ""                        # tuỳ chọn: tên cổng ra nhận stdout (ghi stdout vào file đó)
[lenh.tham_so]
code = ""                              # "" = bắt buộc; khác rỗng = giá trị mặc định
```

## Chỗ thế trong `chuong_trinh`, `thu_muc_chay`, `moi_truong`, `doi_so`

| Viết | Được thay bằng |
|---|---|
| `${vao.X}` | đường dẫn file vào của cổng X |
| `${ra.X}` | đường dẫn phải ghi của cổng ra X |
| `${cha:vao.X}` / `${cha:ra.X}` | thư mục cha của file ở cổng đó |
| `${ts.X}` | giá trị tham số X |
| `${tep:X}` | ghi giá trị tham số X ra file `<lam_viec>/X.txt` rồi thay bằng đường dẫn file đó (cho mã dài) |
| `${lam_viec}` | thư mục nháp của lần chạy |
| `${plugin}` | thư mục chứa `plugin.toml` |
| `${env:TEN}` / `${env:TEN\|mặc định}` | biến môi trường; thiếu và không có mặc định → lỗi |

Một phần tử của `doi_so` có thể là MẢNG CON (nhóm): cả nhóm bị bỏ nếu nó nhắc tới một cổng vào tuỳ chọn không được
cấp, hoặc một tham số có giá trị rỗng. Chỗ thế không rõ tên → lỗi "mô tả sai" ngay khi nạp plugin.

## Đường dẫn bên trong giá trị tham số

Nhiều máy nạp file bằng lệnh trong mã (vd `load("...")`). Trong GIÁ TRỊ của tham số (dùng qua `${ts.X}` hay `${tep:X}`),
viết `{{vao.T}}`, `{{ra.T}}`, `{{lam_viec}}` để được thay bằng đường dẫn tương ứng, dùng dấu `/`:

```toml
tham_so = { code = 'p = load("{{vao.mesh}}") | scale(1.1)' }
```

## Quy ước chạy

- Mã thoát 0 và MỌI file ở cổng ra đã có trên đĩa → thành công. Ngược lại là lỗi, kèm 2000 ký tự cuối của stderr/stdout.
- `KetQua.van_ban` = stdout (cắt còn 20 000 ký tự cuối).
- Plugin không được ghi ra ngoài các đường dẫn `${ra.*}` và `${lam_viec}`; không sửa file vào.
