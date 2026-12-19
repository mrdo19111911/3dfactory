# "λ0 = −23,7°" là gì — tìm nguồn 2026-12-12

## Kết luận
Tìm được. λ0 **không** phải ngả thân hay góc đùi. Nó là **độ lệch ngang của KHUỶU lúc nghỉ** trong phép phân rã `phan_ra` của khớp bản lề (thành phần "mang tay" của cẳng tay so với mặt phẳng gập lý tưởng).

## Định nghĩa (nguồn mã)
`crates/xuong-dong/src/khop.rs:4-11` (struct `PhanRa` ở khoảng dòng 18-31, hàm `phan_ra_diem` dòng 46-58, `phan_ra` dòng 117):
- u = hướng đoạn trên (UpperArm: đầu → đầu LowerArm), w = hướng đoạn dưới (LowerArm: đầu → đầu Hand), lúc nghỉ.
- `toi` = hướng gập (ví dụ TRƯỚC); f = (u × toi)/‖·‖ = trục gập lý tưởng; v = f × u.
- **λ0 = asin(w·f)** (rad): lệch NGANG của cẳng tay ra khỏi mặt phẳng (u, toi). φ0 = atan2(w·v, w·u); g0 = acos(u·w) = góc gập sẵn.
- Dấu: dương/âm theo phía của f; khuỷu TRÁI âm, PHẢI dương (đối xứng).
- Đo trên: `phan_ra(k, UpperArm, LowerArm, Hand, TRUOC)` (toi = TRUOC) trên **khung thật antonia_e (makima)**.

## Số đo lại hôm nay
`cargo run -q -p xuong-dong-tac --offline --example cd_that_khuyu` (example còn chạy, `crates/xuong-dong-tac/examples/cd_that_khuyu.rs:87`, in `λ0 (lệch ngang)`):
| khung | khuỷu | λ0 | φ0 | g0 |
|---|---|---|---|---|
| thật, hạ tay 0° | trái | −23,70° | +24,70° | 33,71° |
| thật, hạ tay 0° | phải | +23,70° | +24,66° | 33,68° |
| thật, hạ tay 45° | trái | −23,63° | +24,69° | 33,65° |
| thật, hạ tay 45° | phải | +23,63° | +24,64° | 33,62° |
| giả (hạt 0) | cả hai | 0,00° | 1,72° | 1,72° |
Vậy "−23,7°" = khuỷu TRÁI, khung thật. Hạ tay 45° chỉ đổi −0,07° (−23,63°). Công thức "λ0 = −23,7° + góc hạ tay của khung A" KHÔNG đúng: góc hạ tay gần như không ảnh hưởng (lệch ≤ 0,07°, không cộng).

## Nguồn gốc trong bản ghi phiên
`74c6ca3c-…jsonl`: câu "Khung thật (hạ tay 0° hay 45° đều cho cùng số): khuỷu nghỉ đã gập sẵn 33,7°, lệch ngang λ0 = −23,7°, gập φ0 = 24,7°" — chính là đầu ra của `cd_that_khuyu` trên. Cùng đoạn: bộ sinh động tác `tay_ts` (`di_bo/tay.rs:59,65`) từng gọi `q_gap_phan_ra(&pr, khuyu, 0.0)` (lech = 0) → bẻ ngang khuỷu 23,7°. Chỗ đó nay đã viết lại nên số không còn trong mã/biên bản; chỉ còn trong example chẩn đoán.
(`ke_hoach/bao_cao/dong.md:23` đã ghi "chưa ghi được định nghĩa"; có thể thay bằng mục này.)
Cũng có `cd_that_ngoi.rs` nhưng nó là chẩn đoán ngồi, không in λ0.

## Kiểm độc lập 2026-12-12 (người kiểm, không phải tác giả)
XÁC NHẬN đúng. `crates/xuong-dong/src/khop.rs:46-58` (`phan_ra_diem`): `lam0 = asin(w·f)` (kẹp ±1), `phi0 = atan2(w·v, w·u)`,
`g0 = acos(u·w)`, f = `truc_gap(u, toi)`, v = f × u — khớp định nghĩa ở trên. Chạy lại `cargo run -q -p xuong-dong-tac --offline
--example cd_that_khuyu`: khung thật hạ tay 0° → λ0 −23,70° / +23,70°, φ0 +24,70° / +24,66°, g0 33,71° / 33,68°; hạ tay 45° →
−23,63° / +23,63°; khung giả 0,00°, g0 1,72° — trùng bảng. Tự soát: cos g0 = cos λ0 · cos φ0 (0,9157 × 0,9085 = 0,832 → 33,7°) nhất quán.
Sai lệch nhỏ: struct `PhanRa` ở dòng 19–32 (file ghi 18–31) — không ảnh hưởng kết luận.
