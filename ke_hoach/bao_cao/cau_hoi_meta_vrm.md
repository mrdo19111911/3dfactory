# Câu hỏi cho người dùng: meta VRM (2026-12-12, miền XUAT/KIEM; chỉ đọc mã, chưa sửa gì)

## Hiện trạng
- Nơi ghi: `crates/xuong-vrm/src/meta.rs` (`meta_json`, ghi `VRMC_vrm.meta`, chuẩn VRM 1.0, `specVersion` "1.0" ở `bo_vrm.rs:102`).
  Kiểu + mặc định: `crates/xuong-xuat/src/kieu_vrm.rs:101-146` (`MetaVrm::default`). App: `crates/xuong-app/src/ghep/xuat.rs:43-46`
  (`them_vrm_mac_dinh`: chỉ đặt `name` = tên nhân vật hoặc "xuong"; phần còn lại mặc định). GUI/CLI chưa có ô nhập meta.
- Mã KHÔNG ghi VRM 0.x (không có `title`/`author`/`allowedUserName`...).
- Giữ chỗ: dấu `CHO_NGUOI_DUNG` (`kieu_vrm.rs:8`); còn dấu này thì ghi vẫn được và có cảnh báo "cần người dùng điền trước khi phát hành" (`meta.rs:55`).

| Trường VRM 1.0 | Giá trị đang ghi | Loại |
|---|---|---|
| `name` | tên nhân vật; nếu rỗng "xuong" (bộ mặc định: "CHO_NGUOI_DUNG: tên mô hình") | TẠM |
| `authors` | ["CHO_NGUOI_DUNG: tác giả"] (golden `vang/xuat/vrm_meta.json` của Python: ["bo_xuong"]; test dùng "xuong-vrm test") | GIẢ/TẠM |
| `licenseUrl` | https://vrm.dev/licenses/1.0/ (giấy phép mẫu, chưa phải quyết định) | TẠM |
| `avatarPermission` | onlyAuthor | mặc định bảo thủ |
| `commercialUsage` | personalNonProfit | mặc định bảo thủ |
| `creditNotation` | required | mặc định bảo thủ |
| `allowRedistribution` | false | mặc định bảo thủ |
| `modification` | prohibited | mặc định bảo thủ |
| `allowExcessivelyViolentUsage` / `allowExcessivelySexualUsage` / `allowPoliticalOrReligiousUsage` / `allowAntisocialOrHateUsage` | false cả 4 | mặc định bảo thủ |
| `version`, `copyrightInformation`, `contactInformation`, `references`, `thirdPartyLicenses`, `otherLicenseUrl` | không ghi | để trống |
| `thumbnailImage` | không có | để trống |

Ràng buộc từ nguồn dữ liệu (`ke_hoach/bao_cao/giay_phep_nguoi_k8.md`): lưới gốc Antonia Polygon là CC-BY 3.0 (phải ghi công
Olaf Delgado-Friedrichs; cổng CharMorph do Upliner), nên meta phải ghi công; dữ liệu tự tính (delta mo_rong_Antonia, thanh NM) chưa có giấy phép riêng.
Q27 trong `CAU_HOI.md` đã đề xuất "riêng tư, cấm thương mại cho tới khi bạn chọn" (cột trả lời chưa có chữ của bạn).

## Danh sách câu hỏi
1. `authors` (VRM 1.0): ai là tác giả ghi trong file? Lựa chọn: một hoặc nhiều chuỗi tên (bắt buộc >= 1). Có ghi công Antonia/Olaf Delgado-Friedrichs vào đây hay vào `copyrightInformation`/`references`? Đang dùng: "CHO_NGUOI_DUNG: tác giả".
2. `name`: tên mô hình đặt thế nào? Lựa chọn: theo tên nhân vật trong app (đang làm) hoặc tên cố định bạn chọn. Đang dùng: tên nhân vật, nếu rỗng "xuong".
3. `licenseUrl`: dùng giấy phép nào cho tệp VRM? Lựa chọn hợp lệ: bất kỳ URL (bắt buộc có giá trị); thường là https://vrm.dev/licenses/1.0/ (VRM Public License 1.0), hoặc URL CC-BY / CC-BY-NC / giấy phép riêng của bạn. Đang dùng: https://vrm.dev/licenses/1.0/ (tạm). Nếu chọn giấy phép riêng, URL đó điền vào `otherLicenseUrl` hay `licenseUrl`?
4. `avatarPermission` (ai được dùng làm avatar): `onlyAuthor` / `onlySeparatelyLicensedPerson` / `everyone`. Đang dùng: onlyAuthor.
5. `commercialUsage` (dùng thương mại): `personalNonProfit` / `personalProfit` / `corporation`. Đang dùng: personalNonProfit.
6. `creditNotation` (ghi công): `required` / `unnecessary`. Đang dùng: required (CC-BY 3.0 của Antonia đòi ghi công nên khuyến nghị giữ `required`).
7. `allowRedistribution` (phân phối lại): true / false. Đang dùng: false.
8. `modification` (sửa đổi): `prohibited` / `allowModification` / `allowModificationRedistribution`. Đang dùng: prohibited.
9. Bốn quyền nhạy cảm: `allowExcessivelyViolentUsage`, `allowExcessivelySexualUsage`, `allowPoliticalOrReligiousUsage`, `allowAntisocialOrHateUsage`: mỗi quyền true / false. Đang dùng: false cả bốn.
10. Trường tuỳ chọn có muốn điền không: `version` (chuỗi phiên bản), `copyrightInformation` (nên có: ghi công CC-BY Antonia), `contactInformation` (email/URL liên hệ), `references` (danh sách nguồn, ví dụ CharMorph/Antonia Polygon), `thirdPartyLicenses` (nếu dùng tài sản bên thứ ba), `otherLicenseUrl`. Đang dùng: không ghi.
11. `thumbnailImage` (ảnh đại diện): có muốn xuất ảnh thu nhỏ? Lựa chọn: có (chọn ảnh/khung chụp) hoặc không. Đang dùng: không có.
12. Có muốn xuất thêm VRM 0.x không? Nếu có, trường 0.x khác tên: `title`, `version`, `author`, `contactInformation`, `reference`, `allowedUserName` (OnlyAuthor / ExplicitlyLicensedPerson / Everyone), `violentUssageName` và `sexualUssageName` (Disallow / Allow), `commercialUssageName` (Disallow / Allow), `licenseName` (Redistribution_Prohibited / CC0 / CC_BY / CC_BY_NC / CC_BY_SA / CC_BY_NC_SA / CC_BY_ND / CC_BY_NC_ND / Other), `otherPermissionUrl`, `otherLicenseUrl`. Đang dùng: không xuất VRM 0.x (chỉ 1.0).
13. Nhập ở đâu: cố định trong cấu hình dự án, hay thêm ô nhập trong giao diện/CLI để mỗi lần xuất tự điền? Đang dùng: chỉ `name` tự điền, còn lại mặc định.
14. Giấy phép dữ liệu người thật `nguoi_k8` (xem `giay_phep_nguoi_k8.md`): chốt giấy phép cho phần dữ liệu tự tính (delta mo_rong_Antonia, thanh NM)? Lựa chọn: CC-BY 3.0 theo Antonia / giấy phép khác bạn chọn / giữ riêng tư.
