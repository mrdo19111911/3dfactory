# Chốt bản Python làm đáp án golden

- Ngày chốt: 2026-12-10 (lần 2, sửa theo biên bản GHEP-0.3). Đường dẫn tính từ gốc dự án `D:\single-person-v4`.
- Môi trường lúc chốt: Python 3.13.17, numpy 2.5.5.
- Cột: md5, sha256 (băm cả file), kích thước byte, số dòng (= số ký tự xuống dòng; "—" với file nhị phân).
- `chốt`: không được đổi. `CHỐT SAU (đang sửa)`: đang có nhóm khác sửa, md5/sha256 ở đây là bản tạm, phải chốt lại khi nhóm đó báo đạt:
  `bo_xuong/phu.py` + mọi `bo_xuong/_phu_*.py` (chờ miền DA), `bo_xuong/_dong_khop.py`, `_dong_thu.py`, `_dong_di.py`, `dong_tac.py`
  (`dong_tac.py`: đang sửa trục bản lề vòng 2; nhịp vai đã kiểm độc lập GIỮ — `xuong/kiem/bien_ban/PY-vai-truc.toml`;
  chờ phiên điều phối báo vòng 2 đạt rồi chốt hẳn. Đổi sang CHỐT SAU 2026-12-10, băm trong bảng là bản trước khi sửa docstring).
- Kiểm lại: `python xuong/vang_py/kiem_chot.py`. Script so cả danh sách file thật (`bo_xuong/*.py` cấp 1, `newcharmorph/*.py`,
  `newcharmorph/loi/*.py`, `newcharmorph/nap/*.py`, `newcharmorph/du_lieu/*`) với bảng: file mới chưa có trong bảng = LECH. Dòng cuối `OK`/`LECH`, mã thoát 0/1.
- Dữ liệu bắt buộc (`DU_LIEU_BAT_BUOC` trong `kiem_chot.py`): 16 file của §4 (7 file dữ liệu + 9 `tham_so_*.json`). Mỗi file phải
  có dòng `chốt` trong bảng và có trên đĩa; thiếu dòng, thiếu file hoặc ghi `CHỐT SAU` → in `[LỖI dữ liệu bắt buộc] <tên>` và LECH.

## 1. `bo_xuong/*.py` (chỉ cấp 1; không vào `_thu`, `tests`, `__pycache__`): 47 file, 18 CHỐT SAU

| file | md5 | sha256 | kích thước (byte) | số dòng | trạng thái |
|---|---|---|---|---|---|
| `bo_xuong/__init__.py` | d41d8cd98f00b204e9800998ecf8427e | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 | 0 | 0 | chốt |
| `bo_xuong/_arkit_ap.py` | b50da5add74fbf75f264b52bba33ff69 | 7efc95ddcb03fb54793d8e4f80e1d3639cdc30614ded833b467a54a46af8a58b | 1348 | 31 | chốt |
| `bo_xuong/_arkit_bang.py` | d6af8e618f0120bcfa8725cd432b31c7 | c8445c7ee33ac65f23d78b466dd368a9e51e0fc84973c8963008c2d6a6b610d9 | 7591 | 97 | chốt |
| `bo_xuong/_arkit_cong_thuc.py` | 4289d9c52886009c6cd86430022b5339 | 45b114932deaf180890ffcee1586fd8efca43e8d4dab55a1c71df925ad270cac | 4572 | 70 | chốt |
| `bo_xuong/_arkit_nguon.py` | 6b444c53b0c8ce4ab6b8618e8761deae | e306ea583d2a27c2b7a701a065c239b31fce114a89d97c36fa59af7405387884 | 5253 | 105 | chốt |
| `bo_xuong/_arkit_ve.py` | c7033f39ce1660aeb56023e511a4ad06 | 5579b030e17fc66724d8f5cd5824199114ee808e3e2ded4be1f75858d131175e | 7482 | 149 | chốt |
| `bo_xuong/_dong_chan.py` | 7b29da876d6aefe534f904bf6042b44f | b3a3f2c6193fa12fce661871ea585f376f62dbc89c8df522228a127e9c9941ad | 9739 | 146 | chốt |
| `bo_xuong/_dong_di.py` | b6a22a7b30a9b5bb4783916fc5c9a7c7 | c2c6066010d0e2227dd2c5354cf45af3c30e07a4494db165147ae15c3e614985 | 8526 | 125 | CHỐT SAU (đang sửa) |
| `bo_xuong/_dong_gia.py` | d9755a1164c09923bad238ddfeef00ab | 9414dfb177b4fe3f2e5abe9079f1ec76dcd18abca92eb7fd5f427f6d6256165a | 4943 | 94 | chốt |
| `bo_xuong/_dong_khop.py` | caa76a61f4def046b505b4acd93f1865 | 579985532942a8469d6e4cd19174f2fd3dbb5acdd37d712e2761f431baa9a065 | 6094 | 104 | CHỐT SAU (đang sửa) |
| `bo_xuong/_dong_tay.py` | c4c38918ba413b386b129e85e590b310 | 8e094e90a574fb515a9ef43bc30ec78f60673a4d3ca0aa4f23055b80edf796a0 | 2976 | 61 | chốt |
| `bo_xuong/_dong_thu.py` | 4b35e328634d2a569226737bb58ccb46 | d8859ff6ef0423699996d5e30f2c5b2d2cd04a6b2ff42b8715c5ab8c4d64e46b | 5963 | 128 | CHỐT SAU (đang sửa) |
| `bo_xuong/_dong_ve.py` | 377f7310095125690b6725a741ee078a | d55a1a49eec39838a8eb8a8a849cc7836b8b56154d420a48729a5f279396371c | 2366 | 51 | chốt |
| `bo_xuong/_dong_xoay.py` | 7cb3990152d77e9520b69286abb93ebd | a9baf87fc8fc423f2edeb6f677591fa39b6fc47d0b8abfbe0a85e6dab6a3c0e6 | 7443 | 137 | chốt |
| `bo_xuong/_glb_dem.py` | 747ff62a43b20b155f7b07866896ffde | bd4750a6106bb5bf527357ff12c9ca5c3e43aa03f9d2518027c4da26fffa28e5 | 4352 | 98 | chốt |
| `bo_xuong/_glb_hoat_anh.py` | 98f295a60cce206d773a04b7cefb82b1 | 63ce99f82d959c959497bc926044793a822a827baff7fd5de0ec41520c271144 | 4014 | 75 | chốt |
| `bo_xuong/_glb_luoi.py` | 43184532dd755c5a416824c484d5dabd | ae0088fdc7c1c931906a82ef59405f714fa7333ec72bd691c89e891acb753e37 | 2609 | 55 | chốt |
| `bo_xuong/_glb_thu.py` | cedf0dcf24e974051b115c42ae69f060 | 06eed60cb3407d3c9e0a8a9b3605bfd67eecf8d126d012ab597fea1042d195f0 | 3603 | 62 | chốt |
| `bo_xuong/_glb_vrm.py` | 0504cf018ab39f1ece12e3daeb01e233 | 4267a840233a7282d3e54bea6ca107d5176a5180e2d56e6dec41e98ed8967dd3 | 2367 | 47 | chốt |
| `bo_xuong/_glb_xuong.py` | 13691a331fd961fc4daf44bcec526926 | e31c1eaf293bbdda1b826501c02f208d61aed5325dd91022ec9ec442385b9f5b | 4011 | 86 | chốt |
| `bo_xuong/_kieu_tep.py` | 29f5ff229d06766873153cd088d2e5fe | c9a12e0b94744a8e2f8df8c4d93d4da51bc64c9637f50d238e28ab54c4910f59 | 2182 | 49 | chốt |
| `bo_xuong/_phu_can.py` | 90cf6b223d712542a46e431b83c7b6b7 | 0cdda70a15035db9af41bf9016ae24f9bcf52929e5607c8fc0da2c1a39759128 | 5984 | 107 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_da.py` | ed0201565bd1d559c99c1145bf4f335f | 91241291ce41d281a1e7bede6e57acfbe65101a3d65ae6055d621e6705324388 | 6070 | 109 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_do.py` | 05539a5e53df4293a3366cf92c85d71c | 28a607d83c3727e3564d4e7cfbd0a6f72ccc663c30435dae0c1b80af607139e8 | 5779 | 107 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_khop.py` | 887c485775c71266705f62e1f200eb44 | 388e7d7380b709e7eed1f0561c0cd27b4296578ebfd3a65b1457f82c9ada2527 | 7172 | 117 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_khop_do.py` | 80fff2a754537eb94560511c05f61f1f | 6e32fba9e5cebaa6d46a6e39290d86b3319a6e8a1638d0e1dafce35cab270bc0 | 3243 | 69 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_khop_gia.py` | 164a6e8f5a96d79e0f3b3822dd38578b | 8304b3838c030ddba56395d8ddfe1df5f889aa5592de1cde306cee191fbcba18 | 5026 | 83 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_luat.py` | b2973f93cc87833d9b44f150e6eb120e | d3f3690cd049fd3cdbe8dc995b2c5c9591a529086944fbea258bdd946bc0a41d | 1765 | 43 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_nuong.py` | fa636478452e70f7f41b5c15b9b02ea0 | f44317b5fdb7fd43beeaed0c0371cb357935439a2dbdc49c52618d527de75c8e | 10409 | 158 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_ong.py` | ce8bb81ffb746affff37ec2b3daed83a | 54ff96d6d3302d53e129d298727cba09ba86d295f3c02f30907f658fb864e18c | 2825 | 50 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_tim_he_so.py` | a2b4d295159031c7344ecd98bfe73450 | fbcb8b9b598734c69d2c05e3fea6e201f3688adc336511588a2b40cca9589a5b | 2456 | 50 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_tu_the.py` | 3d394e2257c24768e522e3196db84f81 | ecc6b347b15b7291944d748074e3a2e165edbb0a2b30df6c7814dae755874684 | 4512 | 84 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_ve.py` | b080ec6979132c49dbdfb454b3a26a8b | 8802dc0b7526a03b769b6a2e92f5c77effe375fa8039a7f243d9d3a4ecad8af5 | 3911 | 77 | CHỐT SAU (đang sửa) |
| `bo_xuong/_phu_vong.py` | a91d308d57a73d1591690c3281bf420d | cc881801377c4982e2f228a953096eae8b9a8298f9faea32ef0cceea69324c37 | 5326 | 73 | CHỐT SAU (đang sửa) |
| `bo_xuong/_tu_ncm_khung.py` | 41b6214cdcf57852e5d761f529436b88 | 298a364bde2081d5e624cc4d91532f0961bdc4bf1692f3b6cb985a24037df687 | 6408 | 121 | chốt |
| `bo_xuong/arkit.py` | ebf8599fbdbc141c54a36e7ad399a4fc | 343d6d88d4edf982bd25c4578c9825805683c52d4505d9a89a3e6f84c002aea7 | 9448 | 182 | chốt |
| `bo_xuong/do_da.py` | 5ee03290af9a14e9da45fabada6117fe | 3f5528d772f122126239f4524910d4d9e18524f2b1bcdd7ff8d48bdf6146cf97 | 8737 | 167 | chốt |
| `bo_xuong/doc_glb.py` | 309f4c338a667639b3538dd88788e44a | 503d6b682ab45dd5731bc412fe6fa130fd62104450dddf30a031ccf2bf4bd596 | 6364 | 133 | chốt |
| `bo_xuong/dong_hoc.py` | dd866b3dc6e1290d06920f9be2d32160 | 2fb9c9975e19772606c33754dd6829ac791d9cbdccd211a6429b599092ec8894 | 6220 | 136 | chốt |
| `bo_xuong/dong_tac.py` | 742c06186ee5b15366a192c2e114b977 | d8ca666abf880d1646a2783bde256e0da62ad0a282cc78fe253001f64a57a5c1 | 4562 | 65 | CHỐT SAU (đang sửa trục bản lề vòng 2; nhịp vai đã kiểm độc lập GIỮ — xuong/kiem/bien_ban/PY-vai-truc.toml; chờ phiên điều phối báo vòng 2 đạt rồi chốt hẳn) |
| `bo_xuong/ghep.py` | fc9f251a9ad04c45dd0bb553c287338a | 3947b480cb90c572ad8d0c01264192a46b25d8fdb9be9914e33cd91d54e6ac9c | 5247 | 107 | chốt |
| `bo_xuong/gia.py` | 4fe937327e9d4c749b0476bef1a78a41 | 6b17ae5f7972f13e1a7ef8de2af7e0dc2678571df315f66f1a395545cc06fd52 | 3303 | 59 | chốt |
| `bo_xuong/kieu.py` | a03822b269879b51eeb53636ebf14deb | f8a482c74cfffd4539ba17c39328f74c76fd938c819de16be529877701a310de | 6412 | 140 | chốt |
| `bo_xuong/phu.py` | ec498b7e73743b4ec653d9948f3e82a2 | 91f8220e4ce2ad89c276c4f673038bdadcb66ccfb88931eb5f04b2bf8dfd3fb5 | 7212 | 106 | CHỐT SAU (đang sửa) |
| `bo_xuong/ten_vrm.py` | 1aa29b8e60e887e82ecd953f827e3bc4 | 0abf3a271514b6c89338f538257561bef99302f8e1473b34fe373c3a9960e67f | 4103 | 68 | chốt |
| `bo_xuong/tu_ncm.py` | d397f25f040156ae9858ab3c07cfbb76 | 0c866a84e9c929f20cd2a3dd7640856fade102808467acc6de538d3999d4c770 | 8883 | 159 | chốt |
| `bo_xuong/xuat_glb.py` | 618be30fb27b7f4b1788412a297469cb | 8a31cc55a1fec82a0cf34ecdebbbffca60ccc77eb94660177e4dc2cac11ea949 | 4521 | 80 | chốt |

## 2. `newcharmorph`: mã tính hình (35 file)

Lấy: `*.py` cấp 1, `loi/*.py`, `nap/*.py`. Bỏ: `blender/` (add-on Blender: bảng, thao tác, bám; không tính hình), `tests/`, `_tam/` (không có `.py`), `__pycache__/`, và phần còn lại của `vi_du/` (ví dụ/công cụ khớp mặt, không trên đường tính).

| file | md5 | sha256 | kích thước (byte) | số dòng | trạng thái |
|---|---|---|---|---|---|
| `newcharmorph/__init__.py` | 3ec223f2744956912ff1fdfa9f95d707 | f1659c1bffe99b7940dde5cfd4d25506fa803cd85abfd14fc9e8f1dd8d827a07 | 1348 | 28 | chốt |
| `newcharmorph/_may_numpy_hinh.py` | cf5ada7a19f9a91c38bbe1a0ae8120ea | c2226a08734b8c1c4a14310eb892332cfa017445d53b62a4ab4fe994bfbb3591 | 6570 | 142 | chốt |
| `newcharmorph/_net_mat_luoi.py` | 060f1f06a7ac6c75f432e4cb23a46cfe | d98c7181fcb7ea422cd7e2d09663f7b5f2326d1315ada3f01c2b5f20d5b66e7c | 9393 | 161 | chốt |
| `newcharmorph/_net_mat_mau.py` | 6034be981d0ffb58d9b94d058c16b8ed | 605c1e09e38bf1c2201f39d089bb75b5d107175fed90c27e8fd0ac35c5d36dc8 | 9523 | 159 | chốt |
| `newcharmorph/_net_mat_ngoai.py` | e753108faebaa245f77a57ba4e685b89 | 2624b9cac9baedcb1aa59aca3d9d7c24d7c62bfc400ed059597a334c6e080fa8 | 4811 | 85 | chốt |
| `newcharmorph/_net_mat_ten.py` | 899edbe404ac3c4e7e90435a271dc435 | 5c6bc4dbd0077c9ca9aa1d92b084e2d1b5c3977ffe6df4e736373c50e8c845f4 | 8097 | 143 | chốt |
| `newcharmorph/_net_mat_ve.py` | 9660594b9b441e6f41139f444acc2ab9 | 62a3e3ca28dea92c88c7af4cbd3bce65bc86261efc117a5e8c1f2485c5bab30a | 3690 | 73 | chốt |
| `newcharmorph/_toc_sinh_da_dau.py` | 28a682d88e961859f7a2c9f356eeb095 | 0a09841542a8593516d8b5ec851f129508d13d4686601038928431a0fe60d2f2 | 7273 | 145 | chốt |
| `newcharmorph/_toc_sinh_than.py` | c80e48b30c87b4bd89cb97ac1fb832e5 | 7a5f8f2702af30816efac8606ec9457a3cba6222551a89322e135a3e8888ea54 | 5257 | 101 | chốt |
| `newcharmorph/gia.py` | 4ebd068a8891c7cff5d8cbe10e66cdcb | 5d2d83e7875f6b1ff6c0039d16b943bbd118f7e3d52e361aac200acf3e896fae | 9726 | 186 | chốt |
| `newcharmorph/kho_tep.py` | 7891f769c5794e02ec65fb54ebb80403 | 2d93de65bc63344472d264b40db56d788dbee8ec754cba01a7e7858fd928103c | 4619 | 112 | chốt |
| `newcharmorph/kieu.py` | c15476b20a1fd3cdf67d4e62302ac8dd | 773ebf87fb0b6430ded33669c12883563a706fb5c99c01e64aeee7ba5c961eb5 | 6268 | 145 | chốt |
| `newcharmorph/may_numpy.py` | 4b4dd87a620d6aa8915bf58f475a1079 | 747338a426d8731d7ab4459e9a1847d97e291628b412daede295c6fcfa207f79 | 9354 | 191 | chốt |
| `newcharmorph/net_mat.py` | 60b387a2593f189ce5f1a2f765bea4f0 | 268f9eae59a402131d17a0c382fbcb45adb6a294962aee3d7948c8c18672dff6 | 8755 | 148 | chốt |
| `newcharmorph/noi_nguoi3d.py` | 1183cd23d2e18ec98e6dcb67ba18e7ed | 7399c0c60c0414db504ff8dcccbcc83e01bd89849ecfb7e6fae81daa5ab1bf69 | 8100 | 150 | chốt |
| `newcharmorph/sinh.py` | acde040bd101ea9427b62cbbacbc4594 | 5599cdaea45ba867016366dc51f5be47c19d76389eb9d3e32a18bf11e794eb33 | 6182 | 127 | chốt |
| `newcharmorph/tham_so.py` | 6fa36ffac4889b8f15f334df1d703175 | 342b59778b4e63e64e1244c22609d7b95bc5ae08a6491a3e4a3d4692b98b5470 | 7578 | 147 | chốt |
| `newcharmorph/thanh.py` | b0f0977a82368f987789d9a7ba9d90f1 | 0c771aeb1f919f479d9687e13080a5051d8177b172ed6f5f77f0f46e83bdb4cf | 9522 | 170 | chốt |
| `newcharmorph/toc.py` | cbc3551ed88e279aa939fd89a8d41e05 | 48208dcbebd0f3fd49b71502878f19318b43394300bc47ae87009aa4f1b1d368 | 5314 | 101 | chốt |
| `newcharmorph/toc_sinh.py` | 795861f6615b444e9d96293ef8f37ede | a8147757081eb9a55b0b07007e3b519a02b0af627d1ade0038482a974165005e | 8784 | 154 | chốt |
| `newcharmorph/tu_the.py` | 45c506f04da58288fb60825877ac626e | 6a9146bcdc41979e1de4ee1ca754964063ee017cd9763595912b49738cfa31ad | 2086 | 45 | chốt |
| `newcharmorph/loi/__init__.py` | ff32ce166b32252332121c60df4e18d6 | 101efa81c3c5e1eda6f72a5e35a1914cc41d92abb9b068185a764d85308210ba | 6443 | 111 | chốt |
| `newcharmorph/loi/_hinh.py` | 7cbd7d14c247729e23075167996dfec4 | e24d715934b7eb8e5b09fde0c0477387f9667b9f0fdc0b7e62fb58455d5b4f7f | 6081 | 168 | chốt |
| `newcharmorph/loi/_thanh.py` | 31533ec8f45f1cbda1c91f8201e03189 | a24bca356099b40d70a6b14697d6d50cdbf14ab2ae867f0363bb37b9a0a37d04 | 2741 | 78 | chốt |
| `newcharmorph/loi/cong.py` | 2f7d6e55f37362cdcda85ba8143cafe0 | 19c9a29982867aab65294e5c0f2a9dbe039ef2378d8fc0d4e1b601cd824d4a10 | 521 | 13 | chốt |
| `newcharmorph/loi/khop.py` | 9df95ef711f25b2ecd6fca180402372a | 50b8553f0669a5e8c96829ab43c54fd3325387ef01bf55d4c6e13cd0d2eba02d | 429 | 13 | chốt |
| `newcharmorph/loi/sinh.py` | f9f3e38bc56f4dc5c3a7d89884e3e9ff | d2efb753df90d1b48599db14c7c8467e04ea5a3a11cd370aa1c334ce56fafea7 | 2234 | 45 | chốt |
| `newcharmorph/loi/tu_the.py` | 1e831face55484b167f6e80bcfa2783b | 7e332e8fd44947b4a63c0f7737f267777d23c13d75c1cbbb9f1a661a2eb180ca | 649 | 17 | chốt |
| `newcharmorph/nap/__init__.py` | c4ccda9571bee17ec404eea8505d75e0 | 6078358a0bf20b9966ec57caf881db1527a4cdeb28e521f485c70687f8385196 | 160 | 4 | chốt |
| `newcharmorph/nap/_lech.py` | 632985c3827902c0a5cc438fe0344124 | 9e4969be5647645467d647a47449a92d8b0d794890d6dfd1c24b3f81ca49934d | 2611 | 60 | chốt |
| `newcharmorph/nap/bang_rigify.py` | c8889d3834989dc56674701874f23298 | 1a821156cf724e6ae333b9e5cb8c4dfc5439bfac2536bfbdefc7c7522e6d361f | 5735 | 92 | chốt |
| `newcharmorph/nap/doc_tho.py` | fbb2f6e2404966175d94214d5818602a | d70a87e547987cef95cef3f0634101a4b5697e1ed34976f8a7f7423d61c6c8a1 | 7130 | 163 | chốt |
| `newcharmorph/nap/nap.py` | 3f8c0e656b2e274d75fc080807b5d131 | 7e17ccd8dfea6f2dcb80aa0c3bdaa9261da1b1ba4affbe334cf1786a6942fb14 | 4786 | 88 | chốt |
| `newcharmorph/nap/ten_morph.py` | 3740448ff75776a36d288498d37cbdfc | aee4d8a07cda1fcd90cc18d0c7db79f479ac77fda728c8fd3c5ed907cc7f750c | 7763 | 168 | chốt |
| `newcharmorph/nap/xuong.py` | d7e74aa6c88f9bb846df35969286dae8 | 8ad570b2bfc61243060c2a07315b431a4938400bba81639b9184a0fb36fbf907 | 9002 | 170 | chốt |

## 3. Script sinh dữ liệu trong `newcharmorph/vi_du/` (4 file, chỉ băm)

| file | md5 | sha256 | kích thước (byte) | số dòng | trạng thái |
|---|---|---|---|---|---|
| `newcharmorph/vi_du/antonia_d.py` | ad7c3edb53005852f548cdeec3c1534a | 1a750fc0f347b34d9ec8557ea11f076df9fe1140f06d08acac21bc9cf32ae5b0 | 2619 | 52 | chốt |
| `newcharmorph/vi_du/antonia_e.py` | ded6162534be95f40a15783125faf49f | 4e0b09d2e145fcd2bd78dccec23c715075cee8798de9ba3c6ac3fb7a494d2d90 | 3919 | 84 | chốt |
| `newcharmorph/vi_du/dong_goi_antonia.py` | e8f25e5f200c2509fe4d79bb5824d334 | cf9edba2d07f9cab52ba44f23d97916b48c441e3ea60ecdd9ebec703c40b7108 | 3741 | 86 | chốt |
| `newcharmorph/vi_du/dong_goi_toc_antonia.py` | 0143b59325f2e3fe78cc4e38a0a281ae | 91951185a10a3ec457f4a2038088046fda96b9e6bb97f09eacf6ae07944e942e | 5264 | 106 | chốt |

## 4. Dữ liệu nguồn `newcharmorph/du_lieu/` (7 file)

| file | md5 | sha256 | kích thước (byte) | số dòng | trạng thái |
|---|---|---|---|---|---|
| `newcharmorph/du_lieu/antonia_d.npz` | d50eb4bd507592aa6d10796214278e9a | f9e2e633638e8d85b86627b6b6f052224ea9b4ba0d98576ea05bcb456e8007ec | 23204217 | — | chốt |
| `newcharmorph/du_lieu/antonia_e.npz` | b7c2cb927100069ae442abb9e592f746 | 98244fd3e38f7fb357899410f77bce35896ae8a80966b051640c5e34bea0cf5c | 38366617 | — | chốt |
| `newcharmorph/du_lieu/antonia_d.da.json` | 3357563fc88829fa9a65be1c28599e79 | 43cfacb6a30b35853716c9c8e620fb8a71ea15d83caa5a0d320985049ba93b44 | 1037 | 39 | chốt |
| `newcharmorph/du_lieu/antonia_e.da.json` | 3357563fc88829fa9a65be1c28599e79 | 43cfacb6a30b35853716c9c8e620fb8a71ea15d83caa5a0d320985049ba93b44 | 1037 | 39 | chốt |
| `newcharmorph/du_lieu/antonia_d.toc.npz` | 66cfc9a6449da6d17d78e5a8751f04ef | 0cbb696dce311a3b51b45da4272b4826cf330f3918bca7fdcb575b59eae9d831 | 1783988 | — | chốt |
| `newcharmorph/du_lieu/antonia_e.toc.npz` | 66cfc9a6449da6d17d78e5a8751f04ef | 0cbb696dce311a3b51b45da4272b4826cf330f3918bca7fdcb575b59eae9d831 | 1783988 | — | chốt |
| `newcharmorph/du_lieu/net_mat_antonia.npz` | 0f67820c70eb3b3a4a90292e446d2afd | 985f04b77115cde181773bd4999de9358811c8f092e8eac53a1fc9be58614963 | 2747229 | — | chốt |

Tham số (`tham_so_*.json`, 9 file):

| file | md5 | sha256 | kích thước (byte) | số dòng | trạng thái |
|---|---|---|---|---|---|
| `newcharmorph/du_lieu/tham_so_makima.json` | 0fe29693a5f1afeeef1172978d56ec93 | 303c8e59ed02419eaaea989314687bed8536cf25152b4730508d31bd24003727 | 17246 | 399 | chốt |
| `newcharmorph/du_lieu/tham_so_makima_E_khop_mat_v3.json` | 3ebe320e95e4afbb8c242d39a0d110d5 | 4a52615d2483c00dffd69f374901852ee5d8666c39127974fd03161df1c389b6 | 39517 | 994 | chốt |
| `newcharmorph/du_lieu/tham_so_makima_chu_T.json` | 50bb688738911e98472ba636c8e74d12 | f2791deaa20b24f3b38742b1cf1fd130b4a9130fb84cf3b182db88ca334e0ac1 | 22735 | 670 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh.json` | 0ab0658344f856e97f6e6dfe6fb7a1ef | 4d6d7620ab294a72f034a5f49952acb783be8406aa5b07db194bc3417f4fd689 | 17251 | 399 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh_E_khop_mat.json` | f4a8ff6f135f0ceef644d45cbcedea12 | 1b79068f000a1c5ba12ba72e72efe994eb4103cc85b6e6233680e5e85e05cf32 | 39175 | 994 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh_E_khop_mat_v3.json` | 45ac9fc3d9944ba830f089b99c6b7f72 | f33baa84f21cbb1d876aaea8615b29e97ce0bbd83ff2cbe782ceba56b0c71580 | 39490 | 994 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh_chu_T.json` | 20c46c6573b814570e6075d5e58c9e6b | bd58207d041e5980bad0b051fcdd0f5644acde8a4b6327f35aaaaa4bdda6f316 | 22691 | 670 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh_mat_mem.json` | 8a6627573c5790ec6bd003bce8fa70da | fcfad01b6e71797e6f70934c833a363d3b0df09504cb4b4f2b6bc4fe986d0208 | 14665 | 483 | chốt |
| `newcharmorph/du_lieu/tham_so_nv_giap_tim_canh_mat_mem_2.json` | 7c4037238981305e34839340a8eb5e09 | cb9e598cdef566c0636903c4b4fb20e6fa7c300bf5344303d85b9ca091ecdb90 | 15033 | 493 | chốt |
