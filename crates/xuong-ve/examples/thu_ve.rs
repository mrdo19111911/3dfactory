//! Thử bộ vẽ trong cửa sổ: cảnh giả 5 vật (`gia::UngDungGia`) — ống nhấp nhô, cầu da, dải tóc, tấm vải, mắt.
//! Chạy: `cargo run -p xuong-ve --example thu_canh --offline` (tên example là `thu_canh` để khỏi trùng `xuong-xem`)
//! Chụp: thêm `XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_CO=640x400 XUONG_XEM_THOAT_SAU=10k XUONG_XEM_CHUP=anh.bmp`.

use xuong_ve::gia::UngDungGia;

fn main() {
    if let Err(e) = xuong_ve::chay(Box::new(UngDungGia::moi())) {
        eprintln!("LỖI: {e}");
        std::process::exit(1);
    }
}
