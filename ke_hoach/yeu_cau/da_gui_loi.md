# Miền DA gửi miền LÕI

## 2026-12-10 — Chốt md5 nhóm xương phụ theo bản vòng 1 (nếu chọn hướng 1)

**Điều kiện:** chỉ áp dụng nếu phiên điều phối chọn **hướng 1** ở câu hỏi 3, mục 7 của `xuong/ke_hoach/bao_cao/da.md`
(chấp nhận vai lệch như bản thật vì gốc là dữ liệu lưới nách/sườn).

**Đề nghị:** chốt md5/sha256 nhóm `bo_xuong/phu.py` + `bo_xuong/_phu_*.py` theo bản ĐANG nằm trong `D:\single-person-v4\bo_xuong`
(= bản vòng 1 đã kiểm độc lập, `xuong/ke_hoach/bao_cao/da_kiem_phu_python.md` mục 10).
**Vòng 2 (`xuong/_thu/da/phu_v2/`) và vòng 3 (`xuong/_thu/da/phu_v3/`) KHÔNG được chép vào `bo_xuong`.**

Đo lại ngày 2026-12-10 bằng `md5sum` / `sha256sum` trong `D:\single-person-v4\bo_xuong`. md5 cả 14 file trùng bảng vòng 1.

| file | dòng | md5 | sha256 |
|---|---|---|---|
| `phu.py` | 106 | `ec498b7e73743b4ec653d9948f3e82a2` | `91f8220e4ce2ad89c276c4f673038bdadcb66ccfb88931eb5f04b2bf8dfd3fb5` |
| `_phu_can.py` | 107 | `90cf6b223d712542a46e431b83c7b6b7` | `0cdda70a15035db9af41bf9016ae24f9bcf52929e5607c8fc0da2c1a39759128` |
| `_phu_da.py` | 109 | `ed0201565bd1d559c99c1145bf4f335f` | `91241291ce41d281a1e7bede6e57acfbe65101a3d65ae6055d621e6705324388` |
| `_phu_do.py` | 107 | `05539a5e53df4293a3366cf92c85d71c` | `28a607d83c3727e3564d4e7cfbd0a6f72ccc663c30435dae0c1b80af607139e8` |
| `_phu_khop.py` | 117 | `887c485775c71266705f62e1f200eb44` | `388e7d7380b709e7eed1f0561c0cd27b4296578ebfd3a65b1457f82c9ada2527` |
| `_phu_khop_do.py` | 69 | `80fff2a754537eb94560511c05f61f1f` | `6e32fba9e5cebaa6d46a6e39290d86b3319a6e8a1638d0e1dafce35cab270bc0` |
| `_phu_khop_gia.py` | 83 | `164a6e8f5a96d79e0f3b3822dd38578b` | `8304b3838c030ddba56395d8ddfe1df5f889aa5592de1cde306cee191fbcba18` |
| `_phu_luat.py` | 43 | `b2973f93cc87833d9b44f150e6eb120e` | `d3f3690cd049fd3cdbe8dc995b2c5c9591a529086944fbea258bdd946bc0a41d` |
| `_phu_nuong.py` | 158 | `fa636478452e70f7f41b5c15b9b02ea0` | `f44317b5fdb7fd43beeaed0c0371cb357935439a2dbdc49c52618d527de75c8e` |
| `_phu_ong.py` | 50 | `ce8bb81ffb746affff37ec2b3daed83a` | `54ff96d6d3302d53e129d298727cba09ba86d295f3c02f30907f658fb864e18c` |
| `_phu_tim_he_so.py` | 50 | `a2b4d295159031c7344ecd98bfe73450` | `fbcb8b9b598734c69d2c05e3fea6e201f3688adc336511588a2b40cca9589a5b` |
| `_phu_tu_the.py` | 84 | `3d394e2257c24768e522e3196db84f81` | `ecc6b347b15b7291944d748074e3a2e165edbb0a2b30df6c7814dae755874684` |
| `_phu_ve.py` | 77 | `b080ec6979132c49dbdfb454b3a26a8b` | `8802dc0b7526a03b769b6a2e92f5c77effe375fa8039a7f243d9d3a4ecad8af5` |
| `_phu_vong.py` | 73 | `a91d308d57a73d1591690c3281bf420d` | `cc881801377c4982e2f228a953096eae8b9a8298f9faea32ef0cceea69324c37` |

Sau khi chốt, miền DA mở DA-2.2…2.7 và giữ golden `xuong/vang/da/phu_*` (sinh theo vòng 1).
Lý do dừng vòng 3 + số đo (lời tác giả, chưa kiểm độc lập): `xuong/_thu/da/phu_v3/BAO_CAO.md`, tóm tắt ở `bao_cao/da.md` mục 2.

- 2026-12-11 (người dùng quyết "Sinh lại đáp án"): sinh lại `xuong/vang/da/do_khuyu_dibo_f15.npz` (md5 `126d0b729280f975175dad5829566651` → `e684a7714fdc016f58c2f115a1d2bffa`) và `do_khuyu_dibo_f31.npz` (`31cf8ebec0c9885a5baeb18b6a2f7cb5` → `6570ce14df89925cf2643165d0d8e629`) theo bản `bo_xuong` hiện tại: `_dong_di.py` `e3878f7cc5272de05f45ee6723f66115`, `_dong_khop.py` `b0c0f3ec6c7283996b29c52ffb33b37a`, `_dong_thu.py` `4e5f12b8e5e27f159fc5854d3a5c7022`, `dong_tac.py` `d7667529b9812d2cbc7296ee1b1b8001`; `do_tong.json` chỉ cập nhật phần đi bộ (`d458b4b9…` → `b265f2cb…`); bản cũ ở `xuong/vang/da/_cu_2026-12-10/`. Nếu Lõi đổi lại `_dong_*.py`/`dong_tac.py` thì hai golden này phải sinh lại.
