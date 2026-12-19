# DA: ba cổng DA-3.12, DA-3.13, DA-5.1 (điều tra 2026-12-14, chưa sửa gì)

Kết luận: cả ba cổng ĐẠT khi chạy lại đúng lệnh trong `kiem/cong/da.toml`. Số "trượt/lỗi" nằm trong `kiem/so_do_tang/do_lai_2026-12-12b.json` (tạo 23:56 ngày 12-12), được chép nguyên sang `tong_hop_2026-12-14.json` và ghi chú trong `da.toml`.

| Cổng | Lệnh | Kết quả chạy lại | Phân loại |
|---|---|---|---|
| DA-3.12 | `cargo test -p xuong-do-da --release --test doi_xung` | 3 lần: exit 0, 7 passed, 0,17-0,19 s | không hồi quy |
| DA-3.13 | `cargo test -p xuong-do-da --release --test tu_the_chuan` | 3 lần: exit 0, 6 passed, 0,44-0,62 s | không hồi quy |
| DA-5.1 | `cargo test -p xuong-do-da --release --test ba_dang -- --include-ignored --test-threads=1` | 3 lần: exit 0, 5 passed, 6,7-6,9 s | không hồi quy |

(Mỗi lần biên dịch đầu 12-21 s. Máy lúc chạy có 4 rustc và vài cargo của phiên khác.)

## Nguyên nhân số cũ (bằng chứng, độ chắc: trung bình-cao)
- Lệnh cổng đúng; test không bị lọc về 0 (7/6/5 test chạy thật).
- Mã 101 ở 0,87-0,98 s: cargo trả 101 khi test hỏng HOẶC khi biên dịch lỗi. Phép đo 12b chạy lúc 23:56, chỉ 1-9 phút sau khi `xuong-da/src/phap.rs` (23:47:54), `song_song.rs` (23:47:55) bị sửa. Ghi "0 tiến trình cargo/rustc" nghĩa là không có ai build song song, nhưng nguồn có thể đang sửa dở hoặc lỗi biên dịch tạm. `ap_a.rs` (21:12), `ba_dang.rs` (18:47), `tu_the_chuan.rs` (19:07), `doi_xung.rs` (12-10) đều cũ hơn phép đo nên không phải thủ phạm.
- 0xC0000374 (hỏng heap) ở DA-3.13, `cong: []`: tiến trình test chết khi chạy, không có kết quả. Không tái hiện được trong 3 lần chạy sạch (ghi nhận: chưa loại trừ hẳn lỗi ngẫu nhiên; nên thấy lại thì chụp log chạy).
- Tệp đo 12b chỉ ghi `giay` và `ma_thoat`, không lưu stderr, nên không chứng minh được lỗi cụ thể. Đây là cái thiếu chính.
- Tiêu đề phản biện: DA-3.12/3.13 trong `tong_hop` chưa được đo lại sau 12-12b (`do_lai_2026-12-13*.json`, `12-14.json` không có ba mục này), nên bảng vẫn mang số cũ.

## Đề xuất (không nới ngưỡng, không sửa test)
1. Không có gì để sửa ở `src/` hay lệnh cổng. Lệnh trong `da.toml` đúng.
2. Đo lại ba mục bằng tiến trình đo sạch của KIEM (ghi cả stderr) rồi thay số trong `tong_hop` và bỏ chú thích "đang trượt/lỗi" trong `da.toml` (người sở hữu file đó làm; lượt này tôi không sửa).
3. Nếu DA-3.13 lại văng 0xC0000374: chạy 20 lần liên tiếp tách riêng để xem có ngẫu nhiên không; nghi ngờ đầu tiên là mã unsafe/numba-kiểu trong `xuong-da/src/{song_song.rs,be_luong.rs}` (bể luồng mới) - đây là giả thuyết, chưa có bằng chứng.
4. Biên bản `DA-3.12/3.13/5.1.toml` giữ "dat" là khớp thực tế hiện nay.

## Chưa làm
Chưa so diff với bản `.truoc_da19_2026-12-12`, chưa chạy 20 lần cho DA-3.13, chưa kiểm xem test có `return` rỗng khi thiếu golden (biên bản DA-3.13 từng nêu rủi ro này ở `tu_the_chuan.rs`; nên kiểm). Dừng theo lệnh "ngừng cargo".

## Bổ sung (sau "chạy tiếp")
1. Lặp: `tu_the_chuan.exe` 20 lần và `doi_xung.exe` 20 lần (chạy từ crates/xuong-do-da): toàn bộ mã thoát 0, không 0xC0000374. `cargo test -p xuong-da --release` 5 lần: cả 5 exit 0, 19 nhóm ok, 0 failed. Không tái hiện được lỗi cũ.
2. Soát `xuong-da/src/{song_song,be_luong,phap}.rs` (chỉ 4 chỗ `unsafe`: song_song.rs:37 `Sync for ConTro`, :64 `from_raw_parts_mut`; be_luong.rs:54 `&*self.ham`, :121 `(*p).vao_lam()`, :159 transmute): KHÔNG thấy đường hỏng heap.
   - Lát ghi rời nhau (`khoang(n,k,i)`), mỗi `i` đúng một lần, `chay` chỉ trả về khi `xong >= so_khoi` (Acquire/Release) rồi `dang_dung == 0`.
   - Thứ tự SeqCst "tăng dang_dung rồi đọc viec" so với "gỡ viec rồi chờ dang_dung==0" ngăn thợ chậm cầm `Viec` đã chết.
   - Panic bị `catch_unwind`, ném lại sau khi chờ đủ. Nhiều test song song cùng bể: `dang_chay.try_lock` → WouldBlock rơi về `chay_tam`; gọi lồng cũng vậy.
   - `phap.rs` hoàn toàn safe: `DEM_LAT` thread_local RefCell không lồng, chỉ số ngoài phạm vi sẽ panic chứ không ghi bậy.
   - Rủi ro nhỏ (không phải lỗi heap): thợ quay chờ 200 µs rồi ngủ, máy đông tải có thể tốn CPU. Không cần sửa.
   - Kết luận: 0xC0000374 ở 12-12b không từ mã này (chưa có test tái hiện vì không tìm thấy lỗi). Giả thuyết còn lại: exe bị ghi đè/đang build dở lúc đo (mức chắc trung bình).
3. Xanh rỗng: KHÔNG có. `tu_the_chuan.rs:12-14` đã `expect(...)` panic khi thiếu golden (`.ok()?` ở dòng 18-24 chỉ là trong hàm nạp, kết quả bị panic ở dòng 14). `doi_xung.rs`: dữ liệu qua `chung_xuyen/mod.rs:119-125` (`tat_ca`, join `expect`) nên panic khi thiếu. `ba_dang.rs:23,49`: `nap(d).unwrap_or_else(panic!(LY_DO_THIEU))`. `tu_the_chuan/ong_gap.rs:14` `return false` là hàm cắt tam giác, không phải thoát sớm của test. Chú ý: 3 test `ba_dang` cổng nặng đều `#[ignore]` (ba_dang.rs:73,87,93), nên lệnh cổng PHẢI có `--include-ignored` (da.toml đã có) - bỏ cờ này thì 3 cổng chạy thành 0 test.
