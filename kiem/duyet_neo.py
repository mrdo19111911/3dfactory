"""NEO: bộ ảnh chuẩn đã được duyệt LẦN ĐẦU ngày 2026-12-12 (9 ảnh = 3 ca gia, nguoi_nghi, di_bo_0_5s × 3 góc), tên PNG -> sha256 PNG.
Lấy nguyên văn từ kiem/anh_chuan/kiem/DUYET.toml thật lúc đó (tệp kiểu cũ: không anh_lan_dau, không [[duyet_them]]).
Dùng để chặn DUYET.toml kiểu cũ bị chèn tay thêm ảnh (duyet_kiem.kiem_lan_duyet). Đây là DỮ LIỆU, không sửa trừ khi người dùng duyệt lại cả bộ."""

NEO = {
    "gia_truoc.png": "4da0764b471d435a9011f16516655aabca8e70550f1a9704a8fd58ef989924c5",
    "gia_ben.png": "bf3352d3be89841cde4099736a3ff897ac6ccaee0dcd5ebc291d0bf898858821",
    "gia_sau.png": "76714cb79567571e08d73ddda6e2afddcaef51a536eeb7d8f000ba2eff105435",
    "nguoi_nghi_truoc.png": "1ee7082148f32b78ce16b2500f3e5d8f69fee8ff111fcdc22fd36e9b1e05a2c7",
    "nguoi_nghi_ben.png": "03c7de8c51e4bad5bff73c35b134db8b6e27aa9d8924b9ed58544ae82c57becc",
    "nguoi_nghi_sau.png": "07b77b6b91b8f8d6ddb437618e96fbbffc2ac276ec975cb0ccb5c37e812e724d",
    "di_bo_0_5s_truoc.png": "9ef1398ddc196da5177dfe4f4fb3b0a5070585c6bbde083a1d26223d7e5c0d20",
    "di_bo_0_5s_ben.png": "fff082997642c2bdc60ecfe937a726bcfcf32a366338794b9e8ed57303b63751",
    "di_bo_0_5s_sau.png": "5cec8a67f71be2875ddc4adf2e65fc096b66e185083a37c2e7712416f8443578",
}

# ĐỢT 2 (2026-12-12): người dùng duyệt 3 ảnh đứng nghỉ và cho THAY ca nguoi_nghi bằng dung_nghi (duyet_thay.py).
# DA_THAY = 3 cặp neo đợt 1 đã bị thay (không được xuất hiện lại trong [anh] khi có [[duyet_thay]]);
# NEO_THAY = 3 cặp neo đợt 2 (sha256 PNG đổi từ BMP kiem/anh_moi/cho_duyet_dung_nghi_121103/, sha BMP nằm ở GHI_CHU.md của _thay_the).
DA_THAY = {t: NEO[t] for t in NEO if t.startswith("nguoi_nghi_")}
NEO_THAY = {
    "dung_nghi_truoc.png": "2facd5de4345126a0688e9083ad1a9785afafad8adaf54eeabf9b5cbaaad2911",
    "dung_nghi_ben.png": "bd4377ff610ff2efc0594f5f0e6c81a2d841b1c97d814cbef099a94aec7042d6",
    "dung_nghi_sau.png": "06ab22580fd7358b5b0302899a557138abfab5f659488a3200b720fa086f68b7",
}
# Bộ neo hợp lệ SAU khi thay = 6 cặp đợt 1 còn lại + 3 cặp đợt 2.
NEO_HIEN = {**{t: h for t, h in NEO.items() if t not in DA_THAY}, **NEO_THAY}

# ĐỢT 3 (2026-12-12, phương án B): người dùng duyệt 3 ảnh mặt cười (đứng nghỉ chữ A, GLB bỏ hoạt ảnh) cho vào bộ 12 qua --duyet-them.
# NEO_MAT = sha256 PNG của 3 ảnh mat_cuoi lấy từ DUYET.toml thật (đã kiểm khớp tệp PNG thật). Khi bộ đang là "bộ neo của dự án"
# (có cặp tên+sha khớp neo), mọi ảnh mat_cuoi_* trong [anh] PHẢI khớp NEO_MAT; vắng cả 3 (trạng thái 9 ảnh) vẫn hợp lệ.
NEO_MAT = {
    "mat_cuoi_truoc.png": "9b7b27946778a96d8ebe987cbd3a8e39f6c9fb61502f2327dc49eea95f58dbf5",
    "mat_cuoi_ben.png": "0d76b8334c5b9bc0e436d84aa417abe0be82ed91793fbc53392a043a7cfb3c45",
    "mat_cuoi_sau.png": "7acdcc2c634d00a7b31edfc5ffae48daf921f0d4e270fbde24f12c409f40250e",
}

# DẤU VẾT của bộ dự án (nguyên văn DUYET.toml thật): bộ "mới hoàn toàn" (0 cặp neo khớp, duyet_moi.py) KHÔNG được mang lời duyệt/nguồn này.
NEO_LOI = frozenset({
    "Duyệt cả 13",
    "duyệt 3 ảnh đứng nghỉ, cho đổi cả hai cách chấm",
    "okie, accepted, please keep going",
    "lời duyệt đến qua phiên điều phối, không phải người dùng gõ trực tiếp ở phiên miền Xuất",
    "lời người dùng 2026-12-12, đến qua phiên điều phối (câu hỏi: duyệt ba ảnh đứng nghỉ và thay ca 'người nghỉ' trong bộ ảnh chuẩn)",
    "lời người dùng 2026-12-12 đến qua phiên điều phối, trả lời câu hỏi chọn bộ ảnh mặt cười A hay B; điều phối diễn giải là chọn và duyệt phương án B (đứng nghỉ chữ A), cho đổi định nghĩa ca mat_cuoi sang GLB bỏ hoạt ảnh",
})
