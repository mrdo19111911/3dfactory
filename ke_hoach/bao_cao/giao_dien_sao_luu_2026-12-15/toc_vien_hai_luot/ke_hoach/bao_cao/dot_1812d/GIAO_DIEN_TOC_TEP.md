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
**Test**: (a) đơn vị: bảng tra đúng tại a = 0, 0,29, 0,35, 0,41, 1; cờ tắt ⇒ dữ liệu ra trùng dữ liệu vào; (b) ảnh xuất của kiểu danh mục trùng byte trước / sau; (c) `#[ignore]` dữ liệu thật: chỉ số lấm tấm của `luoi_trong_thu.rs` trên `mh_elvs_katherine_hair`, `mh_culturalibre_hair_01` giảm ít nhất một nửa so với cờ tắt. Nhật ký: một dòng "làm sắc alpha ảnh tóc: W×H, T ms" (SỬA 2026-12-19: bỏ `<id>` vì nơi tải ảnh lên máy vẽ (`canh.rs::dat_anh_toc`) không biết id; dòng `đặt tóc "<id>"` ngay trước đó cho biết kiểu; không luồn thêm tham số chỉ để ghi nhật ký).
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

## G-9 Đặt tóc = CHỒNG THEO MẮT + CHIẾU XUYÊN TÂM (bản 1812h; THAY G-8: G-8 không được cài vào `src/`)
**Người dùng 2026-12-18 / 19** (bàn trực tiếp ở phiên tóc, nguyên văn): "thiếu gì phép biến đổi hình học 3 chiều f:R3--->R3, mà biến A thành B… Và lipchitz, gần với identity"; "làm sao cho ||u|| nhỏ nhất"; "chồng đầu A lên đầu B, sau đó ánh xạ bằng chiếu xuyên tâm"; "ta dùng sao cho mắt 2 bên trùng nhau về Oz" (Oz của người dùng = trục dọc, trong dữ liệu là y); "sai số 1-2mm thì là hợp lý rồi"; sau khi xem số đo + ảnh: "Lấy cách này".
**Vì sao bỏ G-8** (số ở `toc_om_dau_thu.txt`, 67 kiểu): G-8 nắn từng đỉnh theo hiệu hai khoảng cách ⇒ Lip(u) lớn nhất 4,59 (không bảo đảm đơn ánh), tam giác lật gần như không giảm (3249 → 3234), 27 ms trung vị / 709 ms lớn nhất MỖI kiểu, và không chữa lệch dọc mặt 15,3 mm (đẩy sang P-4). G-9: Lip(u) 0,475, lật 3249 → 2212, 0,3 ms mỗi kiểu + bảng dựng một lần, chữa luôn lệch mặt.
**Luật** (chỉ đường đầu mẫu; A = đầu mẫu của họ tóc, B = nhân vật; f = id + u):
1. CHỒNG: `m' = T(0, Δy, 0)·m`, `m` = `ma_tran_dau_mau` như G-5b (KHÔNG đổi tỉ lệ / xoay / dời ngang, trước–sau); `Δy = y_mắt(B) − (m·mắt_A).y`. `mắt_A` = tâm giữa hai mắt của đầu mẫu (dữ liệu kèm tệp đầu mẫu, xem "Dữ liệu"); `y_mắt(B)` = trung bình y các đỉnh cầu mắt của đúng `nv` đang dựng. Thiếu một trong hai ⇒ `Δy = 0` + một dòng nhật ký (không lỗi).
2. CHIẾU XUYÊN TÂM từ `O` = tâm cầu hộp sọ suy từ hộp đầu `(lo, hi)` của B: `r = ((hi.x − lo.x) + (hi.z − lo.z))/4`, `O = (giữa x, hi.y − r, giữa z)`. Lưới kinh–vĩ quanh O (trục cực +y, bước 3°); mỗi nút hướng ĥ: `r_A`, `r_B` = bán kính mặt NGOÀI CÙNG của A (đã đặt bằng `m'`) / da B dọc tia; `δ = r_B − r_A`, hợp lệ khi cả hai trúng, `|δ| ≤ 25 mm`, và `−ĥ.y < 0,85`. Làm trơn Gauss trên mặt cầu: lượt rộng σ 12° ⇒ bỏ tia lệch quá 5 mm so với nó (vành tai, mũi: hai đầu không có chỗ tương ứng) ⇒ lượt σ 8° cho `δ̄`; `r̄_A` và độ tin `c` = phần trọng số Gauss rơi vào tia hợp lệ. Mỗi đỉnh tóc `x`: `ĥ = (x − O)/|x − O|`, tra song tuyến tính; `h = |x − O| − r̄_A`; `w = trơn(h: 40 → 80 mm)·trơn(−ĥ.y: 0,60 → 0,85)·c·min(1, |x − O|/r̄_A)`; `x' = x + w·δ̄·ĥ` (ngoài da mẫu: cộng dọc tia, giữ độ dày tóc tác giả vẽ; trong da mẫu: co giãn xuyên tâm, về 0 ở O). Độ dời đúng 0 ⇒ KHÔNG cộng (giữ bit).
3. `day_va_do(toi_thieu)` như cũ: chỉ còn là lưới an toàn.
Hằng (bản "s8 lưới 3"): bước 3°, σ 8°, σ rộng 12°, lọc 5 mm, kẹp 25 mm, gần / xa 40 / 80 mm, y tắt 0,60 / 0,85, `r_xa` 0,25 m. σ 4° cho lệch lớn nhất 2,0 mm nhưng Lip 1,20 ⇒ loại. Không vá theo tên kiểu. Vai / lưng của tóc dài: KHÔNG thuộc G-9 (phép chiếu tắt ở hướng chĩa xuống), để bản sau.
**Giao diện lõi** (`crates/xuong-toc/src/`; hàm cũ `ma_tran_dau_mau`, `dat_theo_dau_mau` KHÔNG đổi):
- `xuyen_tam.rs` (chép nguyên thuật toán từ bản thử `crates/xuong-app/tests/om_dau/xuyen_tam.rs`; `Default` của `ThamSoXt` = hằng ở trên): `ThamSoXt`, `DoXt { so_dinh, trung_vi, lon_nhat }` (m), `Doi`, `BangXuyenTam::{dung(mau: &dyn TruongKc, da: &dyn TruongKc, tam: Vec3, ts: &ThamSoXt), doi(p) -> (f32, Vec3), ap(&self, &mut [Vec3]) -> DoXt}`. Dựng bảng được chia luồng (`std::thread::scope`) nhưng kết quả phải trùng từng bit với bản một luồng.
- `can_dau_mau.rs` thêm: `tam_xuyen_tam(hop_dau: (Vec3, Vec3)) -> Vec3`; `doi_theo_mat(m: Mat4, mat_mau: Vec3, y_mat_nv: f32) -> f32` (không hữu hạn ⇒ 0); `bang_dau_mau(dau_mau: &LuoiToc, m: Mat4, dy: f32, hop_dau: (Vec3, Vec3), da: &dyn TruongKc, ts: &ThamSoXt) -> BangXuyenTam` (tự dựng trường khoảng cách của đầu mẫu đã đặt); `dat_xuyen_tam(t: &LuoiToc, m: Mat4, dy: f32, bang: &BangXuyenTam, da: &dyn TruongKc, toi_thieu: f32) -> (LuoiToc, DoCan, DoXt)` = áp `m` → cộng `Δy` (bỏ khi `Δy == 0`) → `bang.ap` → `day_va_do`.
- SỬA sau review 2026-12-19 (`dot_1812h_toc/review_g9.txt`): (1) lõi có thêm `KcLuong { Mot, Nhieu }`, `BangXuyenTam::dung_n(mau, da, tam, ts, so_luong)`, `trung_bit`; (2) tham số `da` của `bang_dau_mau` đổi thành `&(dyn TruongKc + Sync)` để dò tia phía da cũng chia luồng (nơi gọi đang cầm `KcHop` cụ thể; kết quả trùng từng bit với một luồng). KHÔNG cho `KcHop` báo `song_song()`: va chạm vải (`xuong-pbd/src/va_cham_vai.rs`) đọc hàm ấy, sẽ đổi sang nhiều luồng và có thể đổi ảnh chuẩn; (3) khoá nhớ bảng thêm các bit của `m` (m và hộp đầu suy từ trọng số da + khung, dấu vân hình không băm chúng); (4) `y_mắt(B)` cộng mỗi đỉnh theo số tam giác chứa nó (đúng như bản đo, Δy 15,32 mm): KHÔNG "sửa" thành trung bình theo đỉnh riêng biệt.
**Dữ liệu**: tệp MỚI cạnh tệp đầu mẫu, cùng tên, đuôi `.moc.toml` (ví dụ `ngoai/makehuman_toc/glb/dau_mau_makehuman.moc.toml`; bản app cũ không đọc, `danh_muc.toml` KHÔNG thêm khoá): `mat = [x, y, z]` = tâm giữa hai mắt, hệ toạ độ + đơn vị của chính tệp đầu mẫu. Sinh bằng `ngoai/_cong_cu_toc/moc_dau_mau.py` từ `base.obj` (`helper-l-eye`, `helper-r-eye`).
**App** (`crates/xuong-app/src/`): `KhoToc` thêm `fn dat_dinh_mat(&mut self, _chi_so: Arc<[u32]>) {}` (mặc định không làm gì; kho giả không đổi); nơi dựng các tầng từ `NguonGhep` gọi MỘT lần với chỉ số đỉnh thân của hai cầu mắt (lấy từ `phan_mat`; nguồn không có `phan_mat` ⇒ không gọi). `KhoTocThat::dung` tự tính `y_mắt(B)` = trung bình y các đỉnh ấy trên đúng `nv` được đưa (rỗng / chỉ số ngoài phạm vi ⇒ không có mắt ⇒ `Δy = 0`). `TangToc` và chữ ký `dung(id, nv)` KHÔNG đổi. Nhánh có `dau_mau`: `m` → `Δy` → bảng (NHỚ theo dấu vân của hình `nv` + đường đầu mẫu + `Δy`; cùng nhân vật đổi kiểu tóc KHÔNG dựng lại bảng) → `dat_xuyen_tam`. Hai kiểu cũ (`can_vao_than`), kiểu sinh bằng mã, kho giả: trùng từng bit như trước.
**Nhật ký** (mỗi lần đặt): `chồng theo mắt: Δy … mm (mắt mẫu …, mắt nhân vật …)` hoặc lý do `Δy = 0`; `bảng xuyên tâm: dựng … ms, nút hợp lệ a/b` (hoặc `dùng lại`); `chiếu xuyên tâm "<id>": N đỉnh, trung vị … mm, lớn nhất … mm`.
**Cổng** (dữ liệu thật là bài `#[ignore]`, so với đường G-5b đo trong CÙNG bài):
- (a) đơn vị, hình giả: cầu 90 mm → elip (95; 83; 100) mm ⇒ đỉnh gần da lệch ≤ 0,5 mm ở lưới mịn (bước 2°, σ 4°: đo 0,478, chứng minh công thức chép đúng bản thử) và ≤ 0,75 mm ở hằng mặc định (bước 3°, σ 8°: đo 0,581; SỬA 2026-12-19 01:00: bản ghi đầu của mục này gán nhầm số 0,48 của lưới mịn cho hằng mặc định; σ rộng hơn thì hình giả méo mạnh (δ −7..+10 mm) bị làm trơn nhiều hơn; trần 0,75 để bắt hồi quy, chuẩn của người dùng là 1–2 mm), đỉnh có `h ≥ xa` không dời (bit); đầu mẫu ≡ da và `Δy = 0` ⇒ `dat_xuyen_tam` trùng từng bit `dat_theo_dau_mau`; `doi_theo_mat` đúng với ma trận có co + dời; bảng không phụ thuộc số luồng.
- (b) lệch da đầu của f (đỉnh da đầu mẫu qua f tới da B): trung vị ≤ 1,0 mm, p90 ≤ 2,0 mm (đo 0,64 / 1,71; lớn nhất 3,01 ở đỉnh). Lip(u) lớn nhất trên cạnh tóc < 1 (đo 0,475).
- (c) tam giác lật (tổng 67 kiểu) không tăng so với G-5b (đo 3249 → 2212; "lật thật" 2074 → 1499).
- (d) VIẾT LẠI cổng "số đỉnh bị đẩy giảm ≥ 5 lần" của G-8 (phiên điều phối cho phép 2026-12-18 23:10): số đỉnh `day_va_do` phải đẩy chia ba loại: (a) ở vùng đầu và trên đầu mẫu vốn cách da ≥ 1 mm = "đẩy do lệch hình"; (b) ở vùng đầu nhưng vốn chìm / chạm da trên chính đầu mẫu (tác giả vẽ thế); (c) ở thân, xa đầu mẫu > 40 mm (tóc dài chạm vai / lưng). Đo G-5b: 13.525 / 58.748 / 17.253 ⇒ 85 % số đỉnh bị đẩy là loại (b), (c), không phép khớp hình đầu nào giảm được và cũng không nên giảm; cổng cũ đo nhầm thứ. Cổng mới: tổng loại (a) ≤ một nửa G-5b (đo 13.525 → 5.140; G-8 thử: 7.679).
- (e) lộ da: xem "Thước lộ da" bên dưới. KHÔNG nới ngưỡng 1 % / 3 %.
- (f) thời gian: áp ≤ 30 ms mỗi kiểu (đo 0,32 ms trung vị, 7,7 ms lớn nhất, bản `thu`); dựng bảng in số (đo 259 ms một luồng, bản `thu`).
- (g) nhân vật khác (in số, không chặn): đầu to Δy +17,0 mm, lệch 0,70 / 1,98 / 3,33 mm, Lip 0,553, lật 3259 → 2176; đầu nhỏ Δy +13,6, lệch 0,55 / 1,37 / 2,69, Lip 0,431, lật 3429 → 2484.
**Thước lộ da** (đổi THƯỚC, không đổi ngưỡng; người dùng được báo 2026-12-19, không phản đối): thước cũ (`thung_toc.rs`: dải cố định 0–25 / 25–40 mm dưới đỉnh đầu nhân vật) sai khi chân tóc được nâng đúng ý người dùng: đỉnh đầu cao hơn mép trên lông mày 93,2 mm ⇒ mép dưới dải = 53 mm trên lông mày; chân tóc `grinsegold_wig_bun_blonde_braids` 46 → 56 mm ⇒ dải ăn vào TRÁN, báo 1,55 → 8,53 % trong khi ảnh trước / bên / trên kín (`_log/dot_1812h/om_dau/to_lo_da.png`); trên đầu nhỏ, `short04` đường cũ THỦNG đỉnh, đường mới kín mà thước cũ chấm 8,5 → 13,3 % (`to_lo_da_dau_nho.png`). Thước mới "lộ da do đặt tóc": trong phần da đầu mà kiểu tóc CHE trên đầu mẫu, tỉ lệ diện tích KHÔNG còn được che sau khi đặt sang nhân vật (cùng phép thử che của `thung_toc.rs`; điểm da chuyển sang B bằng chính f). Cổng: số kiểu ≥ 1 % không quá 7; không kiểu ≥ 3 % ngoài kiểu vốn hở trên đầu mẫu. Số theo thước cũ vẫn in kèm (G-5b 12 / 5 kiểu; G-9 3 / 2). SỐ THEO THƯỚC MỚI (2026-12-19, `toc_om_dau_thu.txt` mục 14, `_log/dot_1812h/om_dau/tom_ho_fit.txt`; vùng đỉnh rộng = da đầu mẫu cao hơn mắt mẫu + 50 % khoảng mắt → đỉnh; bài tự kiểm hình giả đầu mẫu ≡ da cho đúng 0): số kiểu ≥ 1 % / ≥ 3 % (trong ngoặc: số kiểu ≥ 3 % KHÔNG thuộc nhóm vốn hở): Antonia G-5b 9 / 2 (1: `culturalibre_hair_05`) → G-9 1 / 0 (0); đầu to 10 / 3 (2) → 1 / 0 (0); đầu nhỏ 8 / 2 (1) → 1 / 0 (0). Lớn nhất G-9: `elvs_witchy_lil_bob` 1,5 % (bằng G-5b; ảnh không thấy hở, có thể là đường rẽ ngôi). `short04` 14,7 → 0 % (ảnh: G-5b thủng đỉnh, G-9 kín); `ponytail01` 1,3 → 0,3 %. Nhóm vốn hở trên đầu mẫu (≥ 3 %): `elvs_braided_rows`, `grinsegold_wig_bun_blonde_braids`, `ponytail01`, `rehmanpolanski_hair_bun_brown`, `short04`. ⇒ G-9 ĐẠT cổng lộ da, G-5b KHÔNG đạt. Chưa kiểm: tính trên toàn bộ phần da được che (cả bên / gáy) G-9 hơi cao hơn (trung vị 4,5 so với 3,8 %; dự đoán: cả mái tóc lên 15 mm nên viền gáy / mai lên theo, chưa xem ảnh vùng này); vùng đỉnh chỉ có 222 điểm mẫu.
**Chưa kiểm / nợ**: mới đo trên Antonia + hai thanh đầu to / nhỏ (hai thanh mặt dài / ngắn chỉ dời cằm ⇒ chưa có nhân vật mắt cao / thấp khác thường); lệch da đầu đo trên chính mặt đã dùng dựng bảng; vùng mặt / tai không khớp bằng bán kính (1,5 / 8,5 / 30,8 mm) nên tóc ôm sát tai có thể còn lệch; `elvs_short_side_do` vẫn ngồi sâu vào đầu mẫu (nợ G-7).

## G-10 NÂNG MẢNH TO: giữ khe cho CẢ MẶT tam giác tóc, không chỉ đỉnh (bản sau 1812h; người dùng chọn 2026-12-19: "Nâng mảnh to"; luật SỬA cùng ngày sau số đo, xem "Số đo chốt luật")
**Gốc** (`dot_1812h_toc/goc_lo_sau.txt` mục 1 và 3): `nguon_toc::day_khoi_da` chỉ bảo đảm ĐỈNH cách da ≥ 1 mm. Tam giác to và phẳng nằm trên sọ cong thì ruột võng xuống ≈ L²/8R (cạnh 38 mm, R 90 mm ⇒ ≈ 2 mm) nên nằm DƯỚI da dù ba đỉnh ở trên da: `mh_culturalibre_hair_18` 19/19 tam giác lộ, `mh_elvs_witchy_lil_bob` 13/13, `mh_grinsegold_wig_bow_tie` 7/8; nửa sau đầu lộ da 3,56 / 1,08 / 0,72 %. (Gốc thứ hai, bước chuyển G-7 dìm tấm tóc vào đầu mẫu 9–20 mm: KHÔNG sửa ở lượt này, ghi nợ.)
**Luật** (bản lượt 6, ĐẠT cổng (b) trên 67 kiểu ngày 2026-12-19): sau mỗi bước đặt có đẩy đỉnh, mọi ĐIỂM MẪU trên mặt tam giác phải cách da ≥ `khe_mat` = nửa khe đỉnh (0,5 mm). Chỉ chữa mảnh **VÕNG** (mặt phẳng nằm trên da trơn cong): nâng CẢ BA đỉnh theo pháp tuyến da tại từng đỉnh. Mảnh **XUYÊN** (vắt qua vật mỏng như vành tai, hoặc nằm trong khe hẹp giữa hai mặt da) để NGUYÊN, không nâng một phần. Mảnh là "võng" khi đủ ba điều: (1) thiếu ≤ L²/(6·`BK_CONG`) = độ võng lớn nhất của tam giác cạnh L trên mặt có bán kính cong ≥ `BK_CONG`; (2) hiệu quả nâng `hq ≥ HIEU_QUA` trên hình gốc; (3) NÂNG THỬ cả ba đỉnh đúng mức cần thì ở vị trí thử vẫn `hq ≥ HIEU_QUA` (không đụng mặt da đối diện).
**Hiệu quả nâng** `hq` của một mảnh ở một vị trí = `min` trên các điểm mẫu gần da p (kc < `khe_mat + NANG_TRAN`: chỉ chúng mới có thể thiếu khe khi đỉnh dời ≤ `NANG_TRAN`) của `Σ_i b_i(p) · (n_i · g(p))`; b = toạ độ trọng tâm của mẫu; `n_i` = pháp tuyến da tại đỉnh i ĐO MỘT LẦN trên hình gốc (cũng là hướng nâng của đỉnh ở mọi lượt, không đo lại ở vị trí đã nâng); g(p) = hướng ra ngoài của trường kc tại p (đã kiểm trên da thật: đúng cả trên lẫn dưới da, `_log/dot_1812i/day_mat/kc_huong.txt`); không có mẫu gần da ⇒ hq = 1. Nghĩa: kc của mẫu p tăng bao nhiêu (bậc một) khi cả ba đỉnh cùng nâng 1 đơn vị ⇒ ba đỉnh nâng ≥ thieu / hq thì mọi mẫu gần da lên ≥ thieu.
**Lõi** (`crates/xuong-toc/src/day_mat.rs`; hàm thuần, tất định, tuần tự):
`pub fn day_mat(dinh: &mut [Vec3], tam: &[[u32; 3]], da: &dyn TruongKc, khe_mat: f32, xet: &dyn Fn(Vec3) -> bool) -> DoMat`
Hằng (mét, `pub const`): `CANH_BO_QUA = 0.008`, `BUOC_MAU = 0.010`, `CHIA_TOI_DA = 8`, `BK_CONG = 0.050`, `NANG_TRAN = 0.008`, `LUOT_TOI_DA = 3`, `HIEU_QUA = 0.7` (không thứ nguyên); riêng tư `THIEU_BO = 1e-5` (thiếu nhỏ hơn coi là đủ: sai số f32).
Phép đo dùng chung `xem(ba vị trí đỉnh, n ba đỉnh, kc ba đỉnh) → (thieu, hq)`: lưới trọng tâm chia = clamp(⌈L / `BUOC_MAU`⌉, 2, `CHIA_TOI_DA`), bỏ ba đỉnh; mẫu có cận dưới 1-Lipschitz từ ba đỉnh ≥ `khe_mat + NANG_TRAN` thì khỏi đo; `thieu = khe_mat − min(khe_mat, kc mẫu)`; `hq` như định nghĩa trên.
Ba pha; kc đỉnh đo lười, mỗi đỉnh một lần mỗi lượt.
**Pha 1, PHÂN LOẠI một lần trên hình GỐC** (trước khi nâng bất cứ gì), từng tam giác theo thứ tự:
1. L = cạnh dài nhất. Bỏ qua nếu L < `CANH_BO_QUA`; hoặc `!xet(trọng tâm)`; hoặc có kc đỉnh không hữu hạn; hoặc (kc đỉnh nhỏ nhất − L) ≥ `khe_mat` (trường kc là 1-Lipschitz).
2. `xem` hình gốc ⇒ `(thieu, hq)`; `thieu ≤ THIEU_BO` ⇒ đủ.
3. `thieu > L²/(6·BK_CONG)`, hoặc pháp tuyến da ở một đỉnh không hữu hạn / bằng 0, hoặc `hq < HIEU_QUA` (kể cả không hữu hạn) ⇒ XUYÊN.
4. NÂNG THỬ: ba đỉnh + `n_i · min(thieu / hq, NANG_TRAN)` (không ghi vào lưới), `xem` ở vị trí thử; `hq_thử < HIEU_QUA` ⇒ XUYÊN (đụng mặt da đối diện). Còn lại là VÕNG.
Tập mảnh võng CỐ ĐỊNH từ đây: các lượt sau KHÔNG phân loại lại (mảnh xuyên không bao giờ được tính bù, dù hàng xóm kéo đỉnh chung của nó lên).
**Pha 2, NÂNG, tối đa `LUOT_TOI_DA` lượt**: với từng mảnh võng chưa bị chặn (lượt sau chỉ đo lại mảnh có đỉnh vừa được nâng), `xem` hình hiện tại; còn thiếu mà `hq < HIEU_QUA` ⇒ mảnh "bị da đối diện chặn" (vĩnh viễn, thôi đòi nâng); còn thiếu và hq đủ ⇒ `bu = thieu / hq` (hq của lượt này); `nang[đỉnh] = max(nang[đỉnh], bu)` cho ba đỉnh (đỉnh chung nhiều mảnh lấy LỚN NHẤT, không cộng). Hết tam giác: `đỉnh += n_i · min(nang, NANG_TRAN − tổng đã nâng của đỉnh)`. Không đỉnh nào đổi ⇒ dừng. Đỉnh không được nâng: không đổi MỘT BIT.
**Pha 3, ĐO lần cuối** các mảnh võng. Mảnh còn thiếu mà có ít nhất một đỉnh đã chạm trần (tổng nâng ≥ `NANG_TRAN`) HOẶC bị da đối diện chặn ⇒ "bị chặn".
`DoMat { so_tam_xet, so_tam_thieu, so_tam_bo, so_tam_vuot, so_dinh_nang, thieu_dau, nang_max, thieu_con, so_luot }` (`Clone, Copy, Debug, Default, PartialEq`; mét). Theo pha 1: `so_tam_xet` (qua bước 1), `so_tam_thieu` (thiếu ở bước 2), `so_tam_bo` (XUYÊN, để nguyên), `thieu_dau` (thiếu lớn nhất của mảnh võng). Theo pha 3: `so_tam_vuot` (mảnh võng bị chặn: trần hoặc da đối diện), `thieu_con` = thiếu lớn nhất của các mảnh võng KHÔNG bị chặn (thước hội tụ: phải ≈ 0). `nang_max` = tổng nâng lớn nhất của một đỉnh; `so_luot` = số lượt có nâng.
*Lịch sử luật trong ngày (vì sao là bản này; số ở `dot_1812h_toc/day_mat.txt` lượt 1–6)*: lượt 1 nâng mọi mảnh thiếu ⇒ 24/67 kiểu không hội tụ (mảnh xuyên vành tai nâng hết trần vẫn thiếu). Lượt 2–3 thêm "hiệu quả" đo bằng NÂNG THỬ một biên độ, phân loại lại mỗi lượt ⇒ 8/67 (mảnh đã nâng gần đủ bị xếp lại thành xuyên; mảnh có đỉnh chạm trần không được tính bị chặn). Lượt 4 phân loại một lần ⇒ 5/67: 10 mảnh, 9 ở vành tai, 9/10 có một đỉnh mà `n_i · g(p) < 0` ở một mẫu gần da (vắt qua vật mỏng; nâng thử một biên độ không thấy), nâng thêm thì thiếu TĂNG (`_log/dot_1812i/day_mat/ket_luot4_goc.tsv`). Lượt 5 thử trong bản sao: chỉ cố định hướng nâng không chữa (vẫn 5); `hq = min` theo TỪNG đỉnh ⇒ 1/67 nhưng xếp nhầm 642 mảnh to trên sọ thành xuyên (L trung vị 91,5 mm: pháp tuyến ở đỉnh xa quay 45–60° một cách tự nhiên) và không thấy mảnh trong khe hẹp (`punkduck_alpha7_long2` #2520). Lượt 6: nội suy theo trọng tâm + nâng thử đúng mức cần ⇒ 0/67, kiểm độc lập 0 vi phạm, võng đỉnh-sau 6.776 / 6.783 của lượt 4, 0 mảnh bị da đối diện chặn trên dữ liệu thật; biến thể chặt hơn (thêm `n_i · g(p) ≥ 0` mọi đỉnh) không thêm gì nên KHÔNG dùng.
**Bổ sung sau review (2026-12-19, `dot_1812h_toc/review_g10.txt`; có hiệu lực)**: (R1) ĐỈNH TRÙNG VỊ TRÍ: GLB tách đỉnh ở đường may UV / pháp tuyến và `nguon_toc` không hàn lại, nên một điểm của mặt tóc có thể là nhiều chỉ số đỉnh. Các đỉnh trùng nhau TỪNG BIT trên hình vào được coi là MỘT đỉnh: mức nâng mỗi lượt của cả nhóm = lớn nhất trong nhóm (hướng nâng và tổng đã nâng tự trùng vì chỉ phụ thuộc vị trí) ⇒ sau `day_mat` các bản sao vẫn trùng nhau từng bit (mặt tóc không nứt). Chỗ nào ở trên nói "đỉnh chung" / "đỉnh RIÊNG" thì hiểu theo VỊ TRÍ, không theo chỉ số. Chỉ lập nhóm khi tập võng khác rỗng. Cổng: (a) thêm ca đường may (hai tam giác kề nhau qua hai cặp đỉnh trùng vị trí, một bên võng một bên không: các cặp vẫn trùng bit, bên võng đủ khe); (b) thêm cột số nhóm bị tách = 0 ở mọi kiểu. (R2) Pha 1 xét L và `xet(trọng tâm)` TRƯỚC khi tra kc ba đỉnh (đường thanh Chân tóc khỏi tra kc cho tam giác ngoài vùng dịch); lượt đầu của pha 2 dùng lại `(thieu, hq)` pha 1 vừa đo trên hình gốc, không đo lại. Cả hai không đổi kết quả một bit. (R3) Pha 2: mảnh "bị da đối diện chặn" vẫn được ĐO lại khi đỉnh của nó vừa dời (chỉ thôi đòi nâng), để pha 3 đếm theo số đo mới nhất. (R4) Lệnh "KHÔNG gọi" ở đoạn Nơi gọi áp cho bước ĐẶT. Ở thanh Chân tóc (`nang_toc`, `dich_chan`) `day_mat` chạy cho MỌI kiểu ở chỗ thanh có dịch, kể cả hai kiểu cũ (nay mặc định nâng 30 / 40 mm) và kiểu máy tạo: cùng nguyên tắc "nơi nào bước đẩy đỉnh chạy thì nâng mặt chạy theo", không vá theo tên kiểu. Cổng (b) đo thêm hai kiểu cũ ở mức nền mặc định (chuỗi `nang_va_day` → `day_mat` như `nang_toc`): `thieu_con ≤ 0,1 mm`, `nang_max ≤ NANG_TRAN`, 0 nhóm tách. (R5) NHỚ KẾT QUẢ ĐẶT (app, `ghep/toc_that.rs`): `KhoTocThat::dung` nhớ MỘT kết quả gần nhất của kiểu từ tệp theo khoá (id, `van_hinh(nv)`, đường tệp, đường đầu mẫu); khoá trùng ⇒ trả bản sao, KHÔNG đặt lại (kéo thanh Chân tóc chỉ còn `nang_toc`; trước đó mỗi nấc kéo chạy lại cả `dat_xuyen_tam`). Kiểu máy tạo không nhớ. Lần trượt khoá hoặc lỗi thì bỏ kết quả cũ trước khi dựng, để `da_dat` luôn khớp. Nhật ký một dòng khi dùng lại. Cổng: gọi `dung` hai lần cùng (id, thân) ⇒ kết quả trùng từng bit và bộ đếm số lần đặt không tăng; đổi thân hoặc đổi id ⇒ đặt lại.
**Nơi gọi** (ba nơi): (1) `can_dau_mau::dat_xuyen_tam`, ngay sau `day_va_do`: `day_mat(.., toi_thieu / 2, &|_| true)` (mọi nơi bước đẩy đỉnh đã chạy, kể cả vai; KHÔNG cần `BangXuyenTam::con_tac_dung`: gỡ); số đo vào `DoXt.mat: DoMat`. (2) app `ghep/toc_vai.rs::nang_toc`, ngay sau `nang_va_day` của từng lưới: `khe_mat = nang_chan::KHE / 2`, `xet(g)` = chỗ thanh Chân tóc có dịch (`DauNang::do_dich(g, m) != 0`); `mm == 0` vẫn không đụng gì. (3) app `ung_dung_toc_song.rs::dich_chan` (tóc đung đưa), ngay sau `nang_va_day`, cùng tham số như (2), trên `tc.luoi.{dinh, tam}`; xương không đổi. KHÔNG gọi ở đường "cũ" (`can_vao_than`, hai kiểu zHairezt: mốc từng bit ở thanh 0 giữ nguyên), không gọi cho kiểu máy tạo, không gọi ở G-5b.
**Nhật ký** (mỗi lần gọi trong app, một dòng): `nâng mảnh to "<id>": xét N tam giác, thiếu khe M (sâu nhất X mm), để nguyên B mảnh xuyên, nâng K đỉnh (cao nhất Y mm), bị trần chặn Z, còn thiếu W mm, T ms` (ở `nang_toc` / `dich_chan` không có id thì ghi `nâng mảnh to sau chân tóc: …`).
**Số đo chốt luật** (`dot_1812h_toc/day_mat.txt` lượt 2; `_log/dot_1812i/day_mat/chan_doan.tsv`, 12.310 tam giác thiếu khe của 67 kiểu trên Antonia, trước khi nâng): đỉnh + sau đầu 6.804 tam giác, 6.792 là võng (nâng thử hiệu quả p1 0,83; thiếu / (L²/300) lớn nhất 0,82 ⇒ không mảnh nào bị điều (1) loại); vành tai 2.758 tam giác ở 50 kiểu, chỉ 837 võng, 1.119 nâng thử hiệu quả < 0,3 (pháp tuyến đỉnh gần vuông góc pháp tuyến chỗ chìm, trung vị cos 0,02) ⇒ nâng không chữa được, bản luật đầu nâng chúng tới hết trần mà vẫn thiếu (24/67 kiểu trượt cổng hội tụ, 76 % số tam giác còn thiếu nằm ở tai); vai 1.190 tam giác, 1.188 võng. Trần 8 mm phủ 97,5 % mảnh võng ở sọ (12 mm: 99,2 %); GIỮ 8 mm vì với 8 mm phần lộ da nửa sau đầu đã về 0,00 % ở cả 67 kiểu, nâng thêm chỉ đẩy lớp tóc trong ra ngoài. Thời gian lúc máy rảnh: `day_mat` trung vị 15,0 ms, lớn nhất 403 ms, tổng 67 kiểu 2.307 ms (`day_va_do`: 24,7 / 866 / 4.050 ms).
**Cổng**:
- (a) đơn vị, da giả là mặt cầu R 90 mm: tam giác cạnh 40 mm có ba đỉnh ở R + 1 mm ⇒ trước: trọng tâm dưới da; sau: mọi điểm trên lưới 2 mm của mặt cách da ≥ 0,2 mm, các điểm mẫu của chính thuật toán ≥ `khe_mat` − 1e-5, `thieu_con ≤ 1e-5`; gọi lần hai nâng 0 đỉnh. Tam giác cạnh < 8 mm, tam giác ở xa, `xet = false`: trùng từng bit. Đỉnh chung hai tam giác thiếu: nâng = mức lớn nhất. Tam giác xuyên một cục nhô nhỏ (thiếu > L²/300) VÀ tam giác xuyên một tấm mỏng nhô ra khỏi cầu (tai giả: thiếu nhỏ, nâng thử không lên): KHÔNG đổi một bit, `so_tam_bo ≥ 1`. Tam giác rất to cần nâng > 8 mm: nâng đúng ≤ `NANG_TRAN`, `so_tam_vuot ≥ 1`. Hai tam giác chung một đỉnh, một cái rất to (đỉnh chung chạm trần) và một cái vừa: cái vừa được tính "bị trần chặn", không làm `thieu_con` lớn. Mảnh xuyên đứng cạnh mảnh võng: đỉnh RIÊNG của mảnh xuyên không đổi một bit và nó không bao giờ được tính bù. KHE HẸP (hai mặt da đối diện cách nhau vài mm, mảnh võng trên một mặt cần nâng quá nửa khe): mảnh thành XUYÊN hoặc "bị chặn", `thieu_con ≤ 1e-5`, đỉnh không đi xuyên mặt đối diện. kc NaN / lưới rỗng: không đổi, không hoảng.
- (b) dữ liệu thật, 67 kiểu trên Antonia (bài `#[ignore]`): mọi kiểu `thieu_con ≤ 0,1 mm`, `nang_max ≤ NANG_TRAN`; kiểm độc lập (mã riêng trong tệp test, cùng định nghĩa, không dùng trạng thái trong của `day_mat`): tam giác nào là võng TRÊN HÌNH TRƯỚC KHI NÂNG (đủ ba điều), sau khi nâng không có đỉnh nào chạm trần và hình cuối có `hq ≥ HIEU_QUA` thì thiếu cuối ≤ 0,1 mm. In bảng theo kiểu (xét / thiếu / để nguyên / vượt / đỉnh nâng / `thieu_dau` / `nang_max` / ms).
- (c) lộ da đo bằng dò tia TỪ NGOÀI VÀO (thước của lượt tra gốc `ngoai/_cong_cu_toc/goc_lo/lop.py`, cùng miền đo): nửa sau đầu, loại "tóc dưới da" (K2): mọi kiểu ≤ 0,10 % (trước: 3,56 / 1,08 / 0,72, còn lại ≤ 0,03); không kiểu nào tăng > 0,05 điểm ở K1 / K2 / K3 của nửa sau đầu hay của gáy. Cách đo điều kiện "không tăng": lưới 1 mm trước; kiểu nào vượt 0,05 điểm ở lưới 1 mm thì đo lại trước / sau ở lưới 0,25 mm và LẤY SỐ LƯỚI MỊN (ngưỡng 0,05 giữ nguyên). Lý do (số đo lượt 4, `mh_afro01`, gáy K3): lưới 1 mm miền gáy chỉ có 5.600 tia nên 0,05 điểm = 2,8 tia; đo được 125 → 129 tia (+0,07 điểm), còn lưới 0,25 mm (89.600 tia) cho 2.096 → 2.081 tia (2,339 → 2,323 %, GIẢM 0,016): chênh ở lưới thô là nhiễu lấy mẫu khi 20 đỉnh gáy dời ~1 mm, không phải tóc hở thêm.
- (d) các cổng G-9 giữ nguyên ngưỡng và phải còn đạt: lệch da đầu, tam giác lật không tăng so với G-5b, đỉnh bị đẩy, lộ da 1 % / 3 %, thời gian `bang.ap` ≤ 30 ms mỗi kiểu. Cổng "đỉnh bị đẩy" đếm đỉnh bị `day_va_do` dời (đúng định nghĩa của nó ở G-9), nên từ G-10 phải đo trên kết quả của `day_va_do`, TRƯỚC `day_mat` (đỉnh do `day_mat` nâng không phải "đẩy do lệch hình"); bài kiểm thêm: số đỉnh khác nhau giữa trước và sau `day_mat` = `so_dinh_nang`. Ngưỡng không đổi.
- (e) hai kiểu cũ ở thanh 0: trùng từng bit như trước.
- (f) thời gian (`--test-threads=1`, ghi tải CPU lúc đo): tổng `day_mat` của 67 kiểu ≤ tổng `day_va_do`; trung vị mỗi kiểu ≤ 30 ms.
**Số đo lượt 6** (`_log/dot_1812i/day_mat/{bang4.tsv, so_sanh_c4.txt, thoi_gian4.tsv, bien_the3_tom.txt}`; 67 kiểu trên Antonia): xét 268.048 tam giác, thiếu khe 13.384, võng 10.584, để nguyên 2.800 (so lượt 4: +259, trong đó vành tai +214), bị chặn 299 (đều do trần), nâng 17.419 đỉnh, `nang_max` 8,0 mm, `thieu_con` 0 ở 67/67; lộ da nửa sau đầu loại "tóc dưới da" tổng 5,44 → 0,00 % (ba kiểu bệnh 3,56 / 1,08 / 0,72 → 0,00); `mh_afro01` gáy trong suốt: lưới 1 mm 2,23 → 2,30, lưới 0,25 mm 2,339 → 2,323 (đạt theo luật đo ở cổng (c)); thời gian: tổng `day_mat` ≈ 3,3 s ≤ `day_va_do` 4,0 s, trung vị 24,9 ms (sát ngưỡng 30), lớn nhất 554 ms; tam giác lật của cổng G-9: 2.213 → 2.602 (ngưỡng 3.249).
**Chưa làm / nợ**: tam giác cạnh 8–20 mm chỉ có mẫu ở ba trung điểm cạnh (chia = 2), ruột có thể còn dưới khe ≈ 0,2 mm (không dưới da; thêm mẫu thì tốn thời gian sát ngưỡng (f)); mẫu có kc NaN bị bỏ qua lặng lẽ; bài `xuong-toc/tests/xuyen_tam.rs` dùng `tam` rỗng nên không phủ G-10 (phủ bằng cổng (b)); mảnh tóc xuyên vành tai (50/67 kiểu, bước này cố ý để nguyên: cần cách khác); G-7 dìm tấm tóc vào đầu mẫu (sửa ở bộ chuyển, phải sinh lại tệp); bài toán tóc dài rủ lên vai / lưng (bước này chỉ giữ khe cho mặt, không xếp lại tóc); đường "cũ" chưa đo có bệnh này không; các lớp tóc xếp chồng có thể đổi thứ tự khi lớp dưới được nâng tới 8 mm (chưa xem ảnh); 171 mảnh võng rất to (2,5 %, ở 7 kiểu) cần nâng > 8 mm nên còn chìm một phần, không thấy từ ngoài trên Antonia.
