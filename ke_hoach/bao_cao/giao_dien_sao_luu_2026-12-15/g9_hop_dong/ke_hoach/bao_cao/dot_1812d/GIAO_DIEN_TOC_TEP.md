# Hợp đồng: thay kiểu tóc máy tạo bằng tóc tải về (18/12, sau quyết định của người dùng ~19:08)

Người dùng (nguyên văn): "suy ra, kiểu tóc là sai> bạn đi tìm các kiểu tóc mẫu 3D trên mạng đi, rồi thay vào".
Căn cứ: `toc_bep_goc.txt` (kiểu sinh bẹp đỉnh đầu 2,3 mm; tóc tệp 13,6–15,7 mm), `toc_mang_makehuman.txt` (nguồn),
`toc_tep_cach_them.txt` (đường ghép hiện có). Tệp này thay phần P-1 của `GIAO_DIEN_TOC_PHONG.md` (P-2, P-3 vẫn làm).

## Nguồn đã duyệt
| Gói | Giấy phép | Trạng thái |
|---|---|---|
| `hair01_cc0.zip`, `makehuman_system_assets_cc0.zip` (chỉ phần tóc), máy chủ tệp chính thức của MakeHuman Community | CC0 | được tải, đặt ở `ngoai/makehuman_toc/` + `NGUON.md` + SHA-256 |
| `hair02_ccby.zip`, `hair03_ccby.zip` (cùng máy chủ) | CC-BY (phải ghi tên tác giả) | CHƯA tải: chờ người dùng trả lời |
| Bộ của tác giả hai kiểu đang dùng (zHairezt, Sketchfab, nhãn CC-BY-4.0) | NGHI LÀ TÀI SẢN RIP | KHÔNG lấy thêm. `toc_mang_kho_mo.txt`: trang gốc của kiểu đuôi ngựa ghi "extracted from the Roblox Studio Marketplace", nhiều kiểu gắn thẻ zepeto / roblox ⇒ nhãn CC-BY do người đăng tự gắn. Hai kiểu đang có: giữ nguyên cho tới khi người dùng quyết (đã báo người dùng 18/12 ~19:25) |
| Sketchfab khác (Pocolov 12 kiểu, CliffUnderside, Greedy Engine, miccall; CC-BY) | CC-BY, phải đăng nhập mới tải | chỉ dùng nếu người dùng tự tải; chưa xem ảnh |
| OpenGameArt OverScore Proxy 1.5 (CC0, 30 kiểu low-poly cách điệu, `.blend` 19,8 MB) | CC0 | dự phòng; không tả thực nên chưa tải |
Cấm: MB-Lab, Epic, tài sản rip, nhân vật trẻ em / học sinh, giấy phép NC / ND / không rõ.

## G-1. Bộ chuyển OBJ → GLB chỉ-có-tóc (tệp mới, không đụng mã Rust)
`ngoai/_cong_cu_toc/obj_sang_glb.py`, CHỈ thư viện chuẩn (phải chạy được với `python -I`; cỡ ảnh / kênh alpha đọc từ đầu tệp PNG). Gọi:
```
python -I ngoai/_cong_cu_toc/obj_sang_glb.py <tệp.obj> <ảnh_màu.png> <ra.glb>
```
- Vào: OBJ của MakeHuman (y lên, mặt +z, đơn vị dm; mặt tứ giác / tam giác; `v`, `vt`, có thể thiếu `vn`), ảnh màu PNG có kênh trong suốt.
- Ra: MỘT GLB 2.0: 1 nút, 1 lưới, 1 nhóm tam giác; `POSITION`, `NORMAL` (tính lại theo diện tích nếu OBJ thiếu), `TEXCOORD_0`
  (v lật: `1 − v`), chỉ số u32; đỉnh tách theo cặp (v, vt) khác nhau; 1 vật liệu: ảnh màu NHÚNG nguyên byte PNG gốc, `alphaMode = "BLEND"`,
  `doubleSided = true`, kim loại 0, nhám 0,8. KHÔNG đổi toạ độ (app tự căn tỉ lệ + dời), KHÔNG kèm đầu / thân / xương.
- Tất định: chạy hai lần trùng từng byte. In một dòng: số đỉnh, số tam giác, hộp bao, cỡ ảnh, có alpha không.
- Từ chối (mã ≠ 0, một dòng lý do): OBJ rỗng, thiếu `vt`, ảnh không phải PNG, ảnh không có alpha (báo, vẫn cho ép bằng `--khong-alpha`),
  > 150.000 tam giác.
- Dữ liệu giả để tự thử: `ngoai/_cong_cu_toc/thu/o_vuong.obj` (1 tứ giác có vt) + `o_vuong.png` 2×2 có alpha → GLB 4 đỉnh, 2 tam giác;
  `python -I ngoai/_cong_cu_toc/thu/thu_chuyen.py` đọc lại GLB bằng chính mã Python (không dùng thư viện glTF) và so từng số.
- Bản ra thật: `ngoai/makehuman_toc/glb/mh_<tên gốc>.glb` (id của kiểu = tên tệp bỏ đuôi; chỉ chữ thường, số, gạch dưới).

## G-2. Bài sàng lọc bằng đúng đường của app (tệp test MỚI, không sửa tệp có sẵn)
`crates/xuong-toc/tests/thu_toc_tep.rs`, `#[ignore]`, chỉ in số; biến `TOC_THU_DS` = danh sách đường GLB tuyệt đối, cách nhau bằng `;`.
Mỗi tệp: đọc GLB → `the_tu_nhom` → `can_vao_than` (thân A mặc định, như các bài tóc tệp khác) → in MỘT dòng:
`id | đỉnh | tam giác | ms căn | tỉ lệ co | % đỉnh ngoài da | min kc mm | đỉnh p50 mm (cách đo của dieu_tra_toc_bep) | mép trán giữa mm dưới đỉnh |
phủ thái dương (có / không ở x = ±56 mm, hàng 0,72) | thấp nhất so với đỉnh đầu mm | tam giác lật so với lưới thô`.
Lỗi đọc / căn của một tệp in `LOI: …` rồi đi tiếp tệp sau (không dừng cả lượt).
Ngưỡng CHỌN (không phải ngưỡng test có sẵn, không nới gì): ≥ 99,5 % đỉnh ngoài da và min ≥ −2 mm (như `toc_that_hai_tep_da_chot`);
đỉnh p50 ≥ 5 mm; mép trán giữa trong 35–110 mm dưới đỉnh; căn < 2 s; 0 đỉnh không hữu hạn.

## ĐỔI HƯỚNG 18/12 ~19:25 (người dùng, nguyên văn): "lấy hết về, không quan tâm giấy phép, vì tôi chỉ dùng cá nhân thôi, không thương mại"
⇒ Bảng "Nguồn đã duyệt" và dòng "Cấm … giấy phép" ở trên HẾT hiệu lực về giấy phép: tải cả `hair02`, `hair03`, dùng cả kiểu ghi AGPL3 / CC-BY;
hai kiểu zHairezt giữ, không hỏi lại. Vẫn cấm: MB-Lab, Epic, nhân vật trẻ em / học sinh. Vẫn chép nguyên văn tác giả + giấy phép vào danh mục.
Đã có 70 GLB ở `ngoai/makehuman_toc/glb/` (`toc_chuyen_g1.txt`). Với 70 kiểu, G-3 cũ (mảng hằng trong mã + ảnh nhúng) bị THAY bằng G-3' dưới đây;
mục "G-3" và "G-4 a" cũ chỉ còn để tham khảo.

## G-3''. Tóc tệp khai trong MỘT tệp danh mục (HIỆU LỰC; thay G-3' bên dưới)
Lý do bỏ G-3': thêm khoá mới vào `xuong/goi/toc/**` làm các bản app CŨ (1812e người dùng đang mở, 1812f) báo lỗi vì bộ đọc gói cũ từ chối khoá lạ.
Danh mục nằm ngoài thư mục gói nên bản cũ không đọc tới: `<SP4_GOC>/xuong/toc_tep/danh_muc.toml`
```toml
an = ["sinh_ngang_cam", "sinh_mai_ngang", "sinh_dai_thang", "sinh_dai_song", "sinh_bui_cao"]  # mã KHÔNG lên bảng Tóc (dự án đang dùng vẫn dựng được)

[[toc]]
id = "mh_long01"                                       # hợp lệ theo `xuong_goi::ma_hop_le`; không trùng nhau / trùng mã gói / trùng 2 kiểu cũ
ten = "Dài thẳng"                                      # bắt buộc (`xuong_goi::kiem_ten`)
tep = "xuong/ngoai/makehuman_toc/glb/mh_long01.glb"    # tương đối từ SP4_GOC, kết thúc .glb, không chứa ".."
anh = "xuong/ngoai/makehuman_toc/glb/mh_long01.png"    # tuỳ chọn: ảnh nhỏ
tac_gia = "…"                                          # tuỳ chọn
giay_phep = "…"                                        # tuỳ chọn
```
Thứ tự trên bảng = thứ tự trong tệp. Thêm kiểu = thêm một khối `[[toc]]` rồi mở lại app (không dựng lại, không cần nạp nóng).
1. Tệp MỚI `crates/xuong-app/src/ghep/toc_tep.rs` (thuần, test bằng chuỗi giả):
   `TocTep { id, ten, tep, anh: Option<String>, tac_gia, giay_phep }`, `BangTocTep { toc: Vec<TocTep>, an: Vec<String> }` (`Default` = rỗng),
   `doc(noi_dung: &str) -> Result<BangTocTep, String>` (khoá lạ / id trùng / đuôi sai / ".." ⇒ lỗi một dòng),
   `doc_tep(goc: &Path) -> (BangTocTep, Option<String>)` (thiếu tệp ⇒ rỗng, không lỗi; hỏng ⇒ rỗng + lỗi một dòng).
2. `ghep/toc_that.rs`: bảng Tóc = 2 kiểu cũ (`NGUON_TOC_DA_CHOT`, KHÔNG đổi) → các `[[toc]]` → các gói tóc không nằm trong `an`. `dung(id)` của kiểu danh mục đi
   đúng đường kiểu tệp cũ (`doc` → `can_vao_than` → `phap_khoi`), nhớ lưới thô theo id; tệp thiếu / hỏng ⇒ lỗi một dòng nêu id + đường. Ảnh nhỏ đọc từ `anh` (nếu có).
3. Chỉ APP THẬT nạp danh mục (ở `ung_dung_chay::dung_app`, cùng chỗ đọc `XUONG_GOI`; biến `XUONG_TOC_TEP=<tệp>` ghi đè đường, `XUONG_TOC_TEP=0` tắt): app dựng trong test
   có bảng rỗng ⇒ mọi test có sẵn chạy y như cũ, KHÔNG sửa khẳng định nào. Cách đưa bảng tới kho tóc ở luồng thợ và tới `goi/toc.rs::chep`: agent chọn cách ít mã nhất
   (không biến toàn cục có thể ghi).
4. Dữ liệu: `ngoai/_cong_cu_toc/sinh_danh_muc.py` (thư viện chuẩn) đọc `ngoai/makehuman_toc/glb/danh_sach.tsv` + `ngoai/_cong_cu_toc/ten_kieu.tsv` (id, tên Việt, nhóm, thứ tự, dùng 1/0)
   → ghi `xuong/toc_tep/danh_muc.toml`.
5. Không đổi: tóc mặc định (D36), `NGUON_TOC_DA_CHOT`, test "đúng 2 tệp", mốc từng bit, ảnh chuẩn, `xuong/goi/**`, định dạng gói.
6. Nhật ký: lúc mở app ghi số kiểu trong danh mục + lỗi danh mục; mỗi lần dựng tóc danh mục ghi id + đường + ms.
Tiêu chí xong: app thật có bảng Tóc = 2 kiểu cũ + các kiểu `mh_*` trong danh mục, không còn 5 kiểu máy tạo; dự án cũ `toc = "sinh_dai_thang"` vẫn có tóc;
test mới cho `toc_tep::doc` + một test app với danh mục tạm (2 khối trỏ vào 2 GLB thật) dựng được tóc; G-4 b–e như cũ.

## G-5. Căn tóc theo ĐẦU MẪU của họ tóc (sửa gốc "tóc tải về bị đặt sai cỡ")
GỐC (bằng chứng: `toc_sang_loc_g2_bang70.txt`; `crates/xuong-toc/src/hop_dau.rs` dòng 4–13): `can_vao_than` ĐOÁN vị trí đầu từ chính lưới tóc
(`cau_trong_toc`: "mặt trong của tóc ≈ da đầu"), giả thiết tóc là MŨ KÍN. Tóc dải thẻ, búi + bím, tóc dày không thoả ⇒ mặt cầu sai ⇒ hệ số co 0,5–1,5
thay vì 0,1 (11 tệp), hoặc tóc nổi cách đỉnh đầu ~100 mm (≥ 5 tệp nữa). Thông tin bị bỏ phí: cả họ MakeHuman được vẽ trên CÙNG một đầu (lưới gốc
`base.obj`) ⇒ vị trí đầu là hằng của cả họ, không cần đoán từng tệp.
LUẬT CHUNG (không vá theo tên): kiểu tóc có khai đầu mẫu thì đặt bằng MỘT phép đồng dạng "đầu mẫu → đầu nhân vật" dùng chung cho cả họ; không khai thì đi đường cũ, không đổi một bit.
1. Dữ liệu: `ngoai/makehuman_toc/glb/dau_mau_makehuman.glb` = phần đầu của thân trong `base.obj` MakeHuman, CÙNG hệ toạ độ + đơn vị với các `mh_*.glb`.
2. `crates/xuong-toc/src/can_dau_mau.rs` (mới; không sửa hàm có sẵn):
   `pub fn ma_tran_dau_mau(dau_mau: &LuoiToc, hop_dau_dich: (Vec3, Vec3), da: &dyn TruongKc) -> (Mat4, KetQuaCan)` (đầu mẫu khít vào da đầu thân)
   `pub fn dat_theo_dau_mau(t: &LuoiToc, m: Mat4, da: &dyn TruongKc, toi_thieu: f32) -> (LuoiToc, DoCan)` (áp `m` rồi đẩy ra ≥ `toi_thieu`)
3. Danh mục: khoá tuỳ chọn `dau_mau = "<đường .glb từ SP4_GOC>"` trong mỗi `[[toc]]` (kiểm như `tep`).
4. App: kiểu có `dau_mau` ⇒ `dung` = đọc đầu mẫu (nhớ theo đường) → `ma_tran_dau_mau` → `dat_theo_dau_mau` → `phap_khoi`; không có ⇒ như G-3''.
Tiêu chí: mọi kiểu của họ có CÙNG hệ số co; kiểu ôm sọ có đỉnh p50 dương và nhỏ; không kiểu nào > 2 s; 2 kiểu cũ + mốc từng bit không đổi; ảnh từng kiểu nhìn đúng trên đầu.

## G-5b. SỬA G-5 theo bằng chứng 18/12 ~19:55 (`toc_can_dau_mau.txt`, bảng `toc_can_dau_mau_bang.txt`; agent chính đã tự đọc 11 dòng)
GỐC THẬT có hai tầng. (1) Toạ độ trong `.obj` là thân của TỪNG TÁC GIẢ, không phải `base.obj`: trên 70 tệp thô chỉ 5 ngồi trên đầu mẫu
(ví dụ `long01` đỉnh p50 −54,8 mm, `short01` +89,5 mm, `sonntag78` lệch −293 mm). Thứ chung cho cả họ là `.mhclo` (mỗi đỉnh tóc = tổ hợp
3 đỉnh `base.obj` + độ lệch × tỉ lệ trục): dựng lại từ `.mhclo` thì 50/70 ngồi đúng, đỉnh p50 trung vị +11,5 mm, 1/70 âm (−0,1 mm).
(2) `cau_trong_toc` đoán đầu từ lưới tóc: sai ×3–×10 ở tóc không phải mũ kín (tỉ số bán kính 0,11–0,33). G-5 chỉ chữa tầng (2); nay chữa cả hai.
1. **Bộ chuyển** (`ngoai/_cong_cu_toc/`): vị trí đỉnh lấy từ `.mhclo` dựng trên `tai_ve/base/base.obj` (mặt + uv giữ của `.obj`; công thức =
   hàm `dung_lai` trong `_log/dot_1812g/dau_mau/kiem_mhclo.py`, chuyển thành module `mhclo.py`). Ghi ra thư mục MỚI
   `ngoai/makehuman_toc/glb_khop/mh_<tên>.glb` (KHÔNG ghi đè `glb/`; ảnh nhỏ vẫn ở `glb/`). Thiếu `.mhclo` / lệch số đỉnh ⇒ một dòng LOI,
   bỏ tệp đó, không âm thầm dùng toạ độ `.obj`. Tất định; gltf-validator 0 lỗi; test dữ liệu giả cho `mhclo.py` (trọng số + độ lệch đã biết).
2. **Danh mục**: `sinh_danh_muc.py` ghi `tep = "xuong/ngoai/makehuman_toc/glb_khop/mh_<tên>.glb"` và
   `dau_mau = "xuong/ngoai/makehuman_toc/glb/dau_mau_makehuman.glb"` cho mọi kiểu MakeHuman (tuỳ chọn `--thu-muc-glb`, `--dau-mau`, `--ra`).
3. **Rust** (`crates/xuong-toc/src/can_dau_mau.rs`, chữ ký như G-5 điểm 2, không đổi): `ma_tran_dau_mau` = khớp DA ĐẦU của đầu mẫu vào da đầu
   nhân vật (thô: mặt cầu da đầu của đầu mẫu → mặt cầu từ hộp đầu đích; tinh: `can_tinh` với khe 0, không số hạng thâm nhập);
   `dat_theo_dau_mau` = áp ma trận + `day_va_do`. Một ma trận cho cả họ, không phụ thuộc lưới tóc.
4. **App**: như G-5 điểm 4 (kiểu có `dau_mau` đi đường mới; không có ⇒ đường cũ, 2 kiểu zHairezt không đổi một bit).
Tiêu chí (trên Antonia mặc định, 70 tệp `glb_khop`): da đầu của đầu mẫu sau khi đặt cách da nhân vật trung vị ≤ 3 mm, p90 ≤ 10 mm (chỉ phần
trên tai); mọi kiểu cùng một hệ số co; đỉnh p50 của tóc ≥ 0 trước khi đẩy ở ≥ 65/70 tệp (tệp không đạt: liệt kê); không kiểu nào > 2 s
(báo riêng kiểu vượt); `-p xuong-toc` đủ bộ + `toc_trung_bit`, `toc_khung_dau`, `cong_toc_phong` không đổi; ảnh từng kiểu do agent chính tự nhìn.
20 tệp còn chìm 6–43 % đỉnh sau `.mhclo`: giả thuyết của agent chính = chân dải tóc cắm vào da đầu có chủ ý (tóc dải thẻ); CHƯA kiểm;
`day_va_do` xử lý phần dư, đo lại sau khi có 1 + 3.

## G-3' (ĐÃ BỊ THAY, chỉ để tham khảo). Tóc tệp là GÓI (thả thư mục vào là có, không dựng lại app; theo D7)
Thư mục gói mặc định `<SP4_GOC>/xuong/goi/toc/<mã>/goi.toml` (đã có 5 gói `sinh_*` trên đĩa + 5 gói nhúng). Mở rộng định dạng gói tóc:
```toml
ten = "Dài thẳng 1"            # bắt buộc, như cũ
thu_tu = 110                   # tuỳ chọn, như cũ
tep = "xuong/ngoai/makehuman_toc/glb/mh_long01.glb"   # MỚI: có khoá này ⇒ kiểu NẠP TỪ TỆP (đường tương đối từ SP4_GOC, phải kết thúc .glb, không chứa "..")
tac_gia = "…"                  # MỚI, tuỳ chọn, chỉ hợp lệ khi có `tep`
giay_phep = "…"                # MỚI, tuỳ chọn, chỉ hợp lệ khi có `tep`
an = true                      # MỚI, tuỳ chọn (mặc định false): gói KHÔNG lên bảng Tóc nhưng dự án đang dùng nó vẫn dựng được
```
Có `tep` mà kèm khoá của bộ sinh (`so_lon`, `phong`, `song`, `mai`, `bui`, `mau`, `[[tham_so]]`…) ⇒ lỗi một dòng.
1. `crates/xuong-toc/src/goi.rs`: `GoiToc { ten, thu_tu, kieu, tep: Option<TepToc>, an: bool }`, `TepToc { duong: String, tac_gia: String, giay_phep: String }`.
   Gói không có `tep` đọc ra y như cũ (5 gói nhúng trùng từng bit `kieu`). Unit test cho từng luật trên (dữ liệu giả là chuỗi toml).
2. `crates/xuong-app/src/ghep/toc_that.rs`:
   - `danh_muc_tu`: 2 kiểu cũ (`NGUON_TOC_DA_CHOT`, KHÔNG đổi mảng này, tên hiển thị như cũ) rồi các gói KHÔNG `an` theo thứ tự; tên gói tệp = `ten`.
     Ảnh nhỏ: `ANH_NHO` nhúng theo mã như cũ; gói tệp không có ảnh nhúng thì đọc `<SP4_GOC>/<tep đổi .glb thành .png>` nếu có (không có: không ảnh).
   - `dung`: gói có `tep` đi đúng đường của kiểu tệp cũ (`doc` → `can_vao_than` → `phap_khoi`); nhớ lưới thô theo (mã, đường) để gói đổi `tep` thì đọc lại.
     Tệp thiếu / hỏng ⇒ lỗi một dòng nêu mã + đường (không panic).
3. `crates/xuong-app/src/goi/toc.rs`: phép so danh sách (dòng ~87) theo các gói KHÔNG `an`; "kiểu đang đội đổi" tính cả `tep` đổi.
4. Dữ liệu (script MỚI `ngoai/_cong_cu_toc/sinh_goi.py`, chỉ thư viện chuẩn, đọc `ngoai/makehuman_toc/glb/danh_sach.tsv` + bảng tên / thứ tự do agent soạn
   `ngoai/_cong_cu_toc/ten_kieu.tsv`): ghi `xuong/goi/toc/mh_<tên>/goi.toml` cho các kiểu ĐƯỢC CHỌN; `an = true` thêm vào 5 gói `sinh_*`
   (cả bản trên đĩa `xuong/goi/toc/sinh_*/goi.toml` lẫn bản nhúng `crates/xuong-toc/goi_mac_dinh/toc/sinh_*/goi.toml`; sao lưu trước).
5. Tóc mặc định KHÔNG đổi (D36). `NGUON_TOC_DA_CHOT`, test "đúng 2 tệp", mốc từng bit, ảnh chuẩn: KHÔNG đổi.
6. Nhật ký: dòng khi dựng tóc gói tệp ghi mã + đường + ms; gói tệp lỗi ghi lý do.
Chọn kiểu: mọi kiểu qua ngưỡng CHỌN của G-2 (số phận các ca trượt: xem `toc_sang_loc_g2.txt` mục LƯỢT 2/3) và nhìn ảnh không hỏng; tóc nam / hình lạ xếp cuối bảng.
Tiêu chí xong: bảng Tóc = 2 kiểu cũ + các kiểu `mh_*` được chọn, không còn 5 kiểu máy tạo; thêm một thư mục gói lúc app đang chạy thì kiểu mới hiện ra
(test với thư mục gói tạm); dự án cũ `toc = "sinh_dai_thang"` vẫn có tóc; G-4 b–e như cũ.

## G-3 (CŨ, đã bị thay). Ghép vào app (MỘT agent, sau khi agent `xuong-toc` P-2 và agent nối hộp hỏi `xuong-app` đã xong)
1. `crates/xuong-toc/src/kieu.rs`: `NGUON_TOC_DA_CHOT` thành mảng N phần tử (2 cũ đứng đầu, GIỮ nguyên thứ tự và nội dung),
   kiểu mới: `tep = "xuong/ngoai/makehuman_toc/glb/mh_<…>.glb"`, `ten` tiếng Việt ngắn ("Dài thẳng", "Ngang vai có mái"…),
   `tac_gia` đúng như ghi trong tệp gốc, `giay_phep = "CC0-1.0"`. Sửa câu chú thích "CHỈ hai nguồn".
2. `crates/xuong-app/src/ghep/toc_that.rs`:
   - `danh_muc_tu`: kiểu sinh thuộc 5 gói NHÚNG không còn lên bảng, TRỪ kiểu đang được dùng (dự án cũ lưu `toc = "sinh_*"` vẫn dựng
     và vẫn thấy mục của mình). Kiểu sinh từ gói ĐỘNG của người dùng vẫn lên bảng như cũ. Không gỡ gói nhúng, không xoá mã bộ sinh.
   - `ANH_NHO` + `crates/xuong-app/anh_toc/mh_<…>.png` (cắt từ ảnh chụp ẩn `tests/chup_toc.rs`, mặc "Bộ công sở").
3. Tóc mặc định KHÔNG đổi (D36: tóc trắng xoã lệch).
4. Test: chữa chữ "đúng 2 tệp" ở `crates/xuong-toc/tests/nguon_toc.rs` thành "mọi tệp trong mảng" với CÙNG ngưỡng; các bài duyệt cả mảng
   tự phủ kiểu mới. Mốc từng bit có sẵn không đổi; kiểu mới cần mốc thì thêm mục MỚI và ghi rõ trong báo cáo. Bài nào của kiểu mới trượt
   ngưỡng có sẵn ⇒ GỠ kiểu đó khỏi mảng (không nới ngưỡng), ghi lý do.
5. Nhật ký: dòng `tang` khi dựng tóc tệp ghi id + tệp + ms (đã có khung nhật ký; chỉ bổ sung nếu thiếu).
6. `ngoai/giay_phep_bo_sung/NGUON.md`: thêm mục tóc (trỏ sang `ngoai/makehuman_toc/NGUON.md`) + ghi lại hai kiểu zHairezt (URL nếu tìm được).

## G-4. Tiêu chí xong (kiểm được)
a. Bảng Tóc: 2 kiểu cũ + 8–10 kiểu mới đủ loại (dài thẳng, dài sóng, ngang vai, có mái, búi, đuôi ngựa, ngắn); không còn 5 kiểu máy tạo.
b. Mỗi kiểu mới: qua ngưỡng G-2; ảnh chụp ẩn trước + bên ở Chân tóc 0 do agent chính tự nhìn: đỉnh đầu phồng, không hở da đầu, không xuyên mặt.
c. Dự án cũ `toc = "sinh_dai_thang"` mở ra vẫn có tóc, không báo lỗi tầng Toc.
d. `-p xuong-toc`, `-p xuong-app`, cổng GD-8.1: 0 trượt; thời gian dựng tóc tệp mới < 2 s (như `dau_cuoi`).
e. Không tệp nào trong `D:\single-person-v4\models\` bị đổi; không xoá tệp nào.

## Việc để sau (không làm ở lượt này)
Xoá mã bộ sinh và 5 gói nhúng (phải hỏi); ghi công tóc vào VRM; đóng gói tệp tóc khi phát hành; tóc CC-BY (chờ trả lời).

## G-6 Làm sắc mép alpha của ảnh tóc DANH MỤC khi vẽ (bản 1812h)
**Gốc** (`toc_luoi_trong.txt`, lượt 1 + 2): tóc thẻ vẽ bằng alpha-to-coverage, MSAA 4 (`xuong-ve/src/toc_the.rs:19`, `ve_vl.rs:70`, `thiet_bi.rs:24`); khi ảnh bị thu nhỏ, `toc.wgsl:67` dùng thẳng alpha trung bình mip ⇒ vùng alpha LƯNG CHỪNG rộng trong ảnh tác giả (viền mềm, đuôi mờ dần, quầng; vẽ cho kiểu trộn alpha) thành lớp chấm / lưới. Tệp gốc và bộ chuyển không lỗi.
**Luật**: với ảnh của kiểu tóc DANH MỤC (`toc_tep/danh_muc.toml`), ngay trước khi đẩy lên GPU và trước khi tạo mipmap: `a' = clamp((a − 0,35)·8 + 0,5, 0, 1)` trên kênh alpha ở mức gốc (bảng tra 256 mục; 2048² ≈ 1,9 ms), RGB giữ nguyên. Shader KHÔNG đổi.
**Chỗ đặt**: `crates/xuong-app/src/canh.rs:209`, ngay trước `bv.tai_anh(&a.anh)`, làm trên bản tạm (KHÔNG sửa `AnhToc.anh` vì đường xuất `ghep/xuat_gop.rs:28` dùng chung ⇒ tệp xuất không đổi một byte). `canh.rs` không biết nguồn kiểu ⇒ cần MỘT cờ đi kèm ảnh (gợi ý: trường `lam_sac: bool` của `AnhToc`, chỉ bật ở nhánh kiểu danh mục trong `ghep/toc_that.rs`); người viết chọn cách ít sửa nhất.
**Không được đổi**: ảnh đẩy lên GPU của 2 kiểu cũ (zHairezt), kiểu sinh bằng mã, kho tóc giả ⇒ trùng từng byte như trước (đo: áp cho tóc trắng mặc định sẽ đổi 20–39 nghìn điểm ảnh; hình mặc định đã duyệt nên giữ). Ảnh chuẩn GD-8.1 dùng kho giả ⇒ không đổi.
**Test**: (a) đơn vị: bảng tra đúng tại a = 0, 0,29, 0,35, 0,41, 1; cờ tắt ⇒ dữ liệu ra trùng dữ liệu vào; (b) ảnh xuất của kiểu danh mục trùng byte trước / sau; (c) `#[ignore]` dữ liệu thật: chỉ số lấm tấm của `luoi_trong_thu.rs` trên `mh_elvs_katherine_hair`, `mh_culturalibre_hair_01` giảm ít nhất một nửa so với cờ tắt. Nhật ký: một dòng "làm sắc alpha ảnh tóc <id>: W×H, T ms".
**NỢ, chưa sửa**: nét đen mảnh quanh đỉnh đầu `mh_punkduck_alpha7_long2` là 56 dải tóc của tác giả nhìn nghiêng mép (không phải alpha; không dò ra lớp chung trên 70 kiểu, bảng `_log/dot_1812g/luoi_trong/lop_khung.tsv`).

## G-7 Kiểu tóc "gắn cứng" không được dựng bằng công thức ngoại suy (sửa bộ chuyển, dữ liệu mới ở `glb_khop_v2/`)
**Gốc** (đo 70 kiểu: `_log/dot_1812h/fit/do_meo_mhclo.py` → `meo_mhclo.tsv`; người dùng chỉ ra bằng ảnh `mh_culturalibre_hair_18` mái dài tới môi): 7 kiểu có MỌI đỉnh tóc tham chiếu cùng MỘT bộ ba đỉnh thân với trọng số ngoại suy (|w| tới ~7). `base.obj` thô KHÔNG phải thân của tác giả (tỉ lệ đầu thô / đầu tác giả, trung vị 59 kiểu: rộng 1,059, cao 1,058, sâu 1,042) ⇒ khác biệt nhỏ ở 3 đỉnh neo bị khuếch đại thành kéo méo cả mái: `culturalibre_hair_18` cao ×1,508 sâu ×1,282; `elvs_witchy_lil_bob` sâu ×1,285; `elvs_short_side_do` sâu ×1,218 quay 5,5°; `elvs_maxwell_hair` sâu ×1,144; `culturalibre_hair_13` cao ×1,128 quay 6,3°. Kiểu gắn mềm (từng đỉnh, 63 kiểu) chỉ bất đẳng hướng trung vị 1,039: không lỗi. Có nhóm cứng một phần: `culturalibre_hair_11` 48 %, `grinsegold_wig_bun_blonde_braids` 22 %, `elvs_lara_hair` 16 %.
**Luật** (theo nhóm đỉnh cùng bộ ba, không theo tên kiểu): nhóm là "cứng" khi đủ lớn và ngoại suy xa (ngưỡng chọn trong khe trống của thống kê thật, ghi trong báo cáo). Với nhóm cứng: (1) khôi phục 3 đỉnh neo trên thân TÁC GIẢ bằng hồi quy tuyến tính `P − lệch = W·[A0;A1;A2]` (P = toạ độ `.obj` của tác giả; phần dư lớn ⇒ `.obj` không khớp `.mhclo` ⇒ đi đường cũ + một dòng cảnh báo); (2) vị trí mới `Q' = Bc + D·(P − Ac)`, `Ac`/`Bc` = trọng tâm 3 đỉnh neo trên thân tác giả / trên `base.obj`, `D = diag(tỉ lệ x, y, z)` lấy từ dòng `x_scale`/`y_scale`/`z_scale` của chính tệp (thiếu ⇒ 1,059 / 1,058 / 1,042); không quay. Đỉnh ngoài nhóm cứng: trùng từng bit kết quả cũ.
**Ra**: thư mục MỚI `ngoai/makehuman_toc/glb_khop_v2/` (KHÔNG ghi đè `glb_khop/`); danh mục thử `_log/dot_1812h/fit/danh_muc_v2.toml`. Agent chính xem ảnh rồi mới đổi `toc_tep/danh_muc.toml`.
**Kiểm**: hình ra so với hình tác giả phải ≈ D (không còn ×1,5); khít đầu mẫu (xuyên / khe) không tệ hơn kiểu mềm; mép mái so với mắt đầu mẫu trước / sau; ảnh trước / sau cạnh ảnh nhỏ của tác giả.

## G-8 Tóc ÔM theo hình đầu: giữ đúng độ cao so với da đầu mà tác giả vẽ (bản 1812h; thay cho ý "bù võng tam giác")
**Người dùng 2026-12-18**: "tất cả các kiểu tóc đều bị đặt xuống quá thấp, thậm chí còn xuyên vào da đầu. Hoặc … độ dày quá thấp"; "khi fit vào đầu, có vẻ bạn KHÔNG resize cho phù hợp với đầu".
**Gốc** (`toc_thung_dinh.txt` + nhật ký app): bước đặt chỉ có MỘT phép đồng dạng (co đều 0,1066, 7 bậc tự do) rồi đẩy đỉnh ra cách da 1 mm. Đầu nhân vật khác HÌNH đầu mẫu (da đầu lệch trung vị 1,87 mm, p90 4,40 mm; nhật ký phiên người dùng, 25 kiểu danh mục đã đội (đếm lại 21:57, số cũ "45–349 / 4,4–11,5" ghi thiếu): mỗi kiểu 12–12.782 đỉnh bị đẩy, trung vị 173, xa nhất 3,8–70,5 mm; trên 30 mm là tóc dài chạm vai / lưng; tóc ngắn chỉ chạm da đầu (`short01`–`04`): 45–173 đỉnh, 4,4–6,5 mm; nặng nhất `elvs_short_side_do` 12.782 đỉnh, `learning_anime_hair` 4.960) ⇒ chỗ da nhân vật nhô hơn thì tóc chìm, bị đẩy về sát da 1 mm ⇒ mất độ phồng tác giả vẽ (bẹp), giữa tam giác võng dưới da (đốm thủng). Bằng chứng: đặt lên chính đầu mẫu 61/67 kiểu sạch, lên nhân vật 11 kiểu hở ≥ 1 %.
**Luật** (chỉ đường đầu mẫu; 2 kiểu cũ `can_vao_than` trùng từng bit): sau khi áp ma trận `m`, với từng đỉnh tóc: `d_m` = khoảng cách có dấu tới ĐẦU MẪU (đo ở hệ đầu mẫu, nhân tỉ lệ của `m`), `d_d` = khoảng cách có dấu tới DA nhân vật, `n` = pháp tuyến ngoài của trường da nhân vật tại đỉnh. `p' = p + w(d_m)·kẹp(d_m − d_d, ±KEP_NAN)·n`, `w` = 1 khi `d_m ≤ GAN_NAN`, giảm trơn về 0 ở `XA_NAN` (khởi điểm: 30 mm, 80 mm, kẹp 25 mm; người viết kiểm trên dữ liệu thật rồi chốt, ghi lý do). Sau đó `day_va_do(toi_thieu)` như cũ làm lưới an toàn.
**Giao diện** (`crates/xuong-toc/src/can_dau_mau.rs`): `dat_theo_dau_mau(t, m, dau_mau: &dyn TruongKc, da: &dyn TruongKc, toi_thieu) -> (LuoiToc, DoCan, DoNan)`; `DoNan { so_dinh, trung_vi, lon_nhat, so_kep }` (m). App (`ghep/toc_that.rs`) dựng trường khoảng cách của đầu mẫu MỘT lần, nhớ cùng ma trận. Nhật ký thêm: `nắn theo đầu: N đỉnh, trung vị … mm, lớn nhất … mm, kẹp K`.
**Không sửa hướng dọc của MẶT**: mắt / lông mày lệch 15,3 mm là lệch TIẾP TUYẾN, do P-4 lo.
**Cổng** (bằng công cụ sẵn có, không ảnh chuẩn mới): (a) đơn vị, hình giả: đầu mẫu cầu, đầu đích elip ⇒ sau nắn, đỉnh gần da giữ `|d_d − d_m| ≤ 0,5 mm`; đỉnh xa hơn `XA_NAN` không dời; `dau_mau` ≡ `da` ⇒ trùng từng bit đường cũ; (b) dữ liệu thật `#[ignore]`: số đỉnh bị đẩy (trung vị 67 kiểu) giảm ít nhất 5 lần; `thung_toc.rs`: số kiểu hở ≥ 1 % không quá số trên đầu mẫu (6) + 1, không kiểu nào hở ≥ 3 % ngoài các kiểu vốn hở trên đầu mẫu; tam giác lật không tăng; (c) thời gian thêm ≤ 30 ms cho kiểu điển hình, in số kiểu nặng nhất.
